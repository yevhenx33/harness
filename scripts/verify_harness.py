#!/usr/bin/env python3
"""Run the canonical Harness verification suite."""

from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
import argparse
import fcntl
import hashlib
import os
import shutil
import signal
import stat
import subprocess
import sys
from tempfile import TemporaryDirectory, TemporaryFile, gettempdir
import threading
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
CHECK_TIMEOUT_SECONDS = 300


def checks(build: Path, target: Path | None = None) -> tuple[tuple[str, tuple[str, ...]], ...]:
    guard = str(build / "guard")
    activation = str(build / "activation")
    sync = str(build / "sync")
    rust_test = ("rustc", "--edition=2021", "--test")
    cargo_test = ("cargo", "test", "--locked", "-j2", "--target-dir", str(target or build / "cargo"), "-p")
    base = os.environ.get("HARNESS_RELEASE_BASE", "main")
    return (
        ("rust-build", ("rustc", "--edition=2021", "scripts/verify_release.rs", "-o", guard)),
        ("release-boundary", (guard, "release", str(ROOT), base)),
        ("activation-source", (guard, "skills", str(ROOT))),
        ("rust-test-build", (*rust_test, "tests/release_activation.rs", "-o", activation)),
        ("release-activation-tests", (activation,)),
        ("sync-test-build", (*rust_test, "scripts/serve_sync_status.rs", "-o", sync)),
        ("sync-status-tests", (sync,)),
        ("skill-discovery-tests", (*cargo_test, "harness-skill-discovery")),
        ("harness-evidence-tests", (*cargo_test, "harness-evidence")),
        ("policy-integrity", (sys.executable, "scripts/verify_policy.py")),
        ("tests", (sys.executable, "-B", "scripts/run_python_tests.py")),
    )


# Only the standalone binaries have build prerequisites. Cargo serializes
# package builds in one target directory. Keep both test commands independent.
REQUIRES = {
    "release-boundary": "rust-build",
    "activation-source": "rust-build",
    "release-activation-tests": "rust-test-build",
    "sync-status-tests": "sync-test-build",
}


def execute(command: tuple[str, ...], environment: dict[str, str], stdout, stderr) -> int:
    with subprocess.Popen(command, cwd=ROOT, env=environment, stdout=stdout, stderr=stderr,
                          start_new_session=True) as process:
        try:
            return process.wait(timeout=CHECK_TIMEOUT_SECONDS)
        except BaseException:
            # A timed-out Cargo or Python runner may still have active children.
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            raise


OUTPUT = threading.Lock()


def run_checks(inventory: tuple) -> list[str]:
    environment = os.environ | {"PYTHONDONTWRITEBYTECODE": "1"}
    for name in ("HARNESS_CATALOG_BIN", "HARNESS_SYNC_SERVER_BIN", "HARNESS_VERIFY_CACHE",
                 "HARNESS_CI_RESTORED", "CARGO_TARGET_DIR"):
        environment.pop(name, None)
    cargo_environment = environment.copy()
    cargo_environment.setdefault("CARGO_PROFILE_TEST_DEBUG", "0")
    cargo_environment.setdefault("CARGO_PROFILE_TEST_INCREMENTAL", "false")
    for _, command in inventory:
        if command[0] == "cargo":
            cargo_environment["CARGO_TARGET_DIR"] = command[command.index("--target-dir") + 1]
            break
    commands = dict(inventory)
    failed = set()

    def gate(name: str) -> None:
        command = commands[name]
        start = time.monotonic()
        with TemporaryFile() as stdout, TemporaryFile() as stderr:
            if REQUIRES.get(name) in failed:
                result = f"blocked by {REQUIRES[name]}"
            else:
                try:
                    env = cargo_environment if command[0] == "cargo" else environment
                    status = execute(command, env, stdout, stderr)
                    result = "ok" if status == 0 else f"failed (exit {status})"
                except (OSError, subprocess.TimeoutExpired) as error:
                    result = f"failed ({error})"
            elapsed = time.monotonic() - start
            with OUTPUT:
                if result != "ok":
                    failed.add(name)
                for stream, destination in ((stdout, sys.stdout), (stderr, sys.stderr)):
                    stream.seek(0)
                    if hasattr(destination, "buffer"):
                        shutil.copyfileobj(stream, destination.buffer)
                    else:
                        for chunk in iter(lambda: stream.read(65536), b""):
                            destination.write(chunk.decode(errors="replace"))
                    destination.flush()
                print(f"[{name}] {result} ({elapsed:.3f}s)", file=sys.stderr, flush=True)

    def lane(names: list[str]) -> None:
        for name in names:
            try:
                gate(name)
            except (OSError, ValueError) as error:
                # Even lost evidence must fail this gate and leave independent
                # work runnable. Reporting itself may have caused the failure.
                with OUTPUT:
                    failed.add(name)
                    try:
                        print(f"[{name}] failed (gate output: {error})", file=sys.stderr)
                    except (OSError, ValueError):
                        pass

    lanes: dict[str, list[str]] = {}
    for name, command in inventory:
        key = "cargo" if command[0] == "cargo" else REQUIRES.get(name, name)
        lanes.setdefault(key, []).append(name)
    # Three rustc builds, two Cargo jobs and at most one fixture compiler.
    if len(lanes) == 1:
        lane(next(iter(lanes.values())))
    else:
        with ThreadPoolExecutor(max_workers=5) as pool:
            list(pool.map(lane, lanes.values()))
    return [name for name in commands if name in failed]


# Reuse only a private Cargo target. Never restore standalone executables or
# cache a verdict. A miss invalidates the slot before Cargo can consult mtimes.
PACKAGES = {"skill-discovery": "harness-skill-discovery", "harness-evidence": "harness-evidence"}
MAX_TARGET_BYTES = 768 * 1024 * 1024
MAX_ENTRIES = 20_000


def fingerprint(files, sources=None) -> bytes:
    digest = hashlib.sha256()
    remaining = MAX_TARGET_BYTES
    contents = {}
    for i, path in enumerate(files):
        info = path.lstat()
        if i >= MAX_ENTRIES or not stat.S_ISREG(info.st_mode):
            raise ValueError(f"unsupported cache input: {path}")
        identity = (info.st_dev, info.st_ino)
        if identity not in contents:
            remaining -= info.st_size
            if remaining < 0:
                raise ValueError("build cache too large")
            with path.open("rb") as source:
                contents[identity] = hashlib.file_digest(source, "sha256").digest()
        digest.update(os.fsencode(path) + b"\0" + str(info.st_mode).encode() + b"\0" + contents[identity])
        if sources is not None and path.suffix == ".rs":
            sources[path] = info
    return digest.digest()


def files_under(root: Path) -> list[Path]:
    # Bound traversal before sorting. Scandir also reports unreadable subtrees.
    pending = [root]
    files = []
    count = 0
    while pending:
        with os.scandir(pending.pop()) as entries:
            for entry in entries:
                count += 1
                if count > MAX_ENTRIES:
                    raise ValueError("too many build entries")
                if entry.is_dir(follow_symlinks=False):
                    pending.append(Path(entry.path))
                else:
                    files.append(Path(entry.path))
    return sorted(files)


def build_inputs(sources=None) -> tuple[bytes, ...]:
    # Bind the target to this checkout, dependency graph and native toolchain.
    # Do not record credentials or unrelated environment values.
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    configs = [cargo_home, *(path / ".cargo" for path in (ROOT, *ROOT.parents))]
    if any((path / config).exists() for path in configs for config in ("config", "config.toml")):
        raise ValueError("custom Cargo configuration")
    if any(key in os.environ for key in ("RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER",
                                         "CARGO_BUILD_TARGET", "CARGO_BUILD_RUSTC", "CARGO_BUILD_RUSTC_WRAPPER")):
        raise ValueError("custom build target or compiler")
    inputs = [ROOT / "Cargo.toml", ROOT / "Cargo.lock"]
    inputs.extend(ROOT / "tools" / name / "Cargo.toml" for name in PACKAGES)
    native = ("cc", "ar", "ld")
    for tool in ("rustc", "cargo", *(os.environ.get(name.upper(), name) for name in native)):
        program = shutil.which(tool)
        if not program:
            raise ValueError(f"missing {tool}")
        inputs.append(Path(program).resolve())
    digest = hashlib.sha256(fingerprint(inputs))
    for tool in ("rustc", "cargo"):
        digest.update(subprocess.check_output([tool, "-vV"], cwd=ROOT, timeout=10))
    for key in sorted(os.environ):
        if key == "CARGO_TARGET_DIR":
            continue
        if key.startswith(("CC_", "AR_", "HOST_CC", "HOST_AR", "TARGET_CC", "TARGET_AR")) or (
                key.startswith("CARGO_TARGET_") and key.endswith(("_LINKER", "_RUNNER"))):
            raise ValueError("custom target toolchain")
        if key in {"CC", "CFLAGS", "AR", "LD", "LDFLAGS", "RUSTFLAGS", "RUSTUP_TOOLCHAIN",
                   "CARGO_HOME", "CARGO_ENCODED_RUSTFLAGS", "CARGO_INCREMENTAL"} or key.startswith(
                       ("CARGO_BUILD_", "CARGO_PROFILE_", "CARGO_TARGET_", "ZSTD_", "PKG_CONFIG_")):
            digest.update(os.fsencode(key + "=" + os.environ[key]) + b"\0")
    shared = fingerprint((ROOT / "scripts" / name for name in ("verify_release.rs", "skill_profiles.rs")), sources)
    return (digest.digest(), *(fingerprint(files_under(ROOT / "tools" / name), sources) +
                              (shared if name == "skill-discovery" else b"") for name in PACKAGES))


def cargo_checks(build: Path, target: Path | None, prepare: bool) -> list[str]:
    inventory = tuple((name, cmd) for name, cmd in checks(build, target) if cmd[0] == "cargo")
    if prepare:
        inventory = tuple(("prepare-" + name, (*cmd, "--no-run")) for name, cmd in inventory)
    return run_checks(inventory)


# Never remove a pre-existing directory on name alone. Only our private
# target has this ownership record, independent of the replaceable seal.
OWNER = b"Harness verifier disposable Cargo target v1\n"


def private_file(path: Path) -> bool:
    info = path.lstat()
    return stat.S_ISREG(info.st_mode) and info.st_uid == os.getuid() and info.st_nlink == 1


def validate_target(target: Path) -> None:
    marker = target / ".harness-owner"
    if (target.is_symlink() or not target.is_dir() or not private_file(marker)
            or marker.stat().st_size != len(OWNER) or marker.read_bytes() != OWNER):
        raise ValueError("unmanaged Cargo target")


def reset_target(target: Path) -> None:
    if target.exists() or target.is_symlink():
        validate_target(target)
        shutil.rmtree(target)
    target.mkdir(mode=0o700)
    (target / ".harness-owner").write_bytes(OWNER)


def restored_checkout(cache: Path) -> bool:
    # The workflow supplies this signal only after validating the archive's
    # provenance and digest. A local cache hit alone grants no timestamp edits.
    runner_temp = os.environ.get("RUNNER_TEMP")
    return (os.environ.get("HARNESS_CI_RESTORED") == "1"
            and os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("RUNNER_ENVIRONMENT") == "github-hosted"
            and os.environ.get("GITHUB_WORKSPACE") == str(ROOT)
            and bool(runner_temp) and cache.is_relative_to(runner_temp))


def align_checkout(sources: dict[Path, os.stat_result], unchanged: set[str]) -> None:
    # Checkout time is newer than a restored build. Only backdate verified
    # Rust inputs of unchanged packages. Never touch Cargo's private metadata.
    with ExitStack() as stack:
        handles = []
        dirs = {}
        for path, original in sources.items():
            parts = path.relative_to(ROOT).parts
            package = "skill-discovery" if parts[0] == "scripts" else parts[1]
            if package not in unchanged:
                continue
            parent = ROOT
            for part in ("", *parts[:-1]):
                directory = parent / part
                if directory not in dirs:
                    if len(dirs) + len(handles) >= 128:
                        raise ValueError("too many checkout inputs")
                    fd = os.open(part or ROOT, os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=dirs.get(parent))
                    stack.callback(os.close, fd)
                    dirs[directory] = fd
                parent = directory
            if len(dirs) + len(handles) >= 128:
                raise ValueError("too many checkout inputs")
            fd = os.open(path.name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK, dir_fd=dirs[parent])
            stack.callback(os.close, fd)
            info = os.fstat(fd)
            if (not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_nlink != 1
                    or not os.path.samestat(info, original) or info.st_ctime_ns != original.st_ctime_ns):
                raise ValueError("unsafe or changed checkout input")
            handles.append((fd, info.st_atime_ns))
        for fd, atime in handles:
            os.utime(fd, ns=(atime, 1_000_000_000))
        print(f"cargo cache: aligned {len(handles)} verified checkout sources", file=sys.stderr)


def refresh(target: Path, seal: Path, inputs: tuple[bytes, ...], sources=None) -> bool:
    # Validate product bytes (including Cargo metadata), not timestamps.
    if target.exists() or target.is_symlink():
        validate_target(target)
    elif seal.exists():
        raise ValueError("seal without an owned target")
    if seal.is_symlink() or (seal.exists() and not private_file(seal)):
        raise ValueError("unmanaged seal")
    size = sum(map(len, inputs)) + hashlib.sha256().digest_size
    previous = seal.read_bytes() if seal.exists() and seal.stat().st_size == size else b""
    if previous and target.is_dir() and previous.startswith(inputs[0]):
        try:
            intact = previous.endswith(fingerprint(files_under(target)))
        except ValueError:
            intact = False
        if intact:
            offset = len(inputs[0])
            dirty = set()
            for name, key in zip(PACKAGES, inputs[1:], strict=True):
                if not previous.startswith(key, offset):
                    dirty.add(name)
                offset += len(key)
            if sources:
                align_checkout(sources, PACKAGES.keys() - dirty)
            if not dirty:
                print("cargo cache: validated", file=sys.stderr)
                return False
            seal.unlink()
            for name in sorted(dirty):
                package = PACKAGES[name]
                print(f"cargo cache: rebuilding {package}", file=sys.stderr)
                subprocess.run(["cargo", "clean", "--frozen", "--target-dir", str(target), "-p", package],
                               cwd=ROOT, timeout=30, check=True)
            return True
    seal.unlink(missing_ok=True)
    reset_target(target)
    print("cargo cache: fresh", file=sys.stderr)
    return True


def verify_cargo(build: Path, cache: Path | None, prepare: bool) -> list[str]:
    lock = None
    try:
        try:
            if cache is None:
                raise ValueError("no trusted cache selected")
            if not cache.is_absolute() or cache.resolve() != cache or cache.is_relative_to(ROOT):
                raise ValueError("cache must be an absolute external directory without symlinks")
            cache.mkdir(mode=0o700, parents=True, exist_ok=True)
            lock = os.open(cache, os.O_DIRECTORY | os.O_NOFOLLOW)
            info = os.fstat(lock)
            if info.st_uid != os.getuid() or info.st_mode & 0o077:
                raise ValueError("cache directory must be private")
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            target, seal = cache / "harness-target-v1", cache / "harness-seal-v1"
            sources = {} if restored_checkout(cache) else None
            inputs = build_inputs(sources)
            changed = refresh(target, seal, inputs, sources)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            print(f"cargo cache disabled: {error}", file=sys.stderr)
            return ["cache-required-for-prepare"] if prepare else cargo_checks(build, None, False)

        failures = cargo_checks(build, target, prepare)
        try:
            if inputs != build_inputs():
                raise ValueError("Cargo inputs changed during verification")
            if (changed or prepare or sources is not None) and not failures:
                # A freshly checked-out source can cause Cargo to rebuild on
                # restored targets even when our content identity matched.
                products = fingerprint(files_under(target))
                expected = b"".join(inputs) + products
                if not changed and seal.read_bytes() == expected:
                    print("cargo cache: unchanged", file=sys.stderr)
                else:
                    seal.unlink(missing_ok=True)
                    with seal.open("xb") as record:
                        record.write(expected)
                    print("cargo cache: sealed", file=sys.stderr)
            elif failures:
                reset_target(target)
                seal.unlink(missing_ok=True)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            print(f"cargo cache invalid: {error}", file=sys.stderr)
            reset_target(target)
            return failures + ["build-integrity"]
        return failures
    finally:
        if lock is not None:
            os.close(lock)


def main(prepare: bool = False) -> int:
    location = os.environ.get("HARNESS_VERIFY_CACHE")
    if location is None and not (os.environ.get("CI") or os.environ.get("GITHUB_ACTIONS")):
        location = str(Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache")) / "harness-verify")
    cache = Path(location) if location and location != "off" else None
    scratch = Path(gettempdir()).resolve()
    if scratch.is_relative_to(ROOT):
        scratch = Path("/tmp")
    with TemporaryDirectory(prefix="harness-verification-", dir=scratch) as directory:
        build = Path(directory)
        if prepare:
            print("harness-prepare: setup only, no verification or tests", flush=True)
            failures = verify_cargo(build, cache, True)
            print("harness-prepare: setup failed" if failures else "harness-prepare: setup only, tests not run")
            return int(bool(failures))
        inventory = checks(build)
        with ThreadPoolExecutor(max_workers=1) as pool:
            cargo = pool.submit(verify_cargo, build, cache, False)
            failures = run_checks(tuple(gate for gate in inventory if gate[1][0] != "cargo"))
            failures = failures + cargo.result()
    if failures:
        print(f"harness-verification: failed ({', '.join(failures)})", file=sys.stderr)
        return 1
    print(f"harness-verification: ok ({len(inventory)} checks)")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("--prepare", action="store_true", help="compile Cargo tests only, without verification")
    raise SystemExit(main(parser.parse_args().prepare))
