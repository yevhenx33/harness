//! Local, read-only check of changed Harness skills against a fresh Codex listing.
#[cfg(unix)]
mod monitor;
#[allow(dead_code)]
#[path = "../../../scripts/verify_release.rs"]
mod release;
#[cfg(unix)]
mod remote;

use release::skill_profiles;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc,
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MAX_RESPONSE: u64 = 8 * 1024 * 1024;
const MAX_PACKAGE: u64 = 16 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug)]
struct Unprofiled(String);
impl std::fmt::Display for Unprofiled {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "new skill is not in the activation profile: {}", self.0)
    }
}
impl std::error::Error for Unprofiled {}

#[cfg(unix)]
fn isolate(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}
#[cfg(not(unix))]
fn isolate(_: &mut Command) {}

fn stop(child: &mut Child) {
    #[cfg(unix)]
    {
        extern "C" {
            fn kill(pid: i32, signal: i32) -> i32;
        }
        // Every child started here owns a new process group.
        let _ = unsafe { kill(-(child.id() as i32), 9) };
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn run(root: &Path, binary: &Path, args: &[&str]) -> Result<Vec<u8>> {
    run_limit(root, binary, args, MAX_PACKAGE)
}

fn scrub_git_environment(command: &mut Command) {
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_NAMESPACE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_GRAFT_FILE",
        "GIT_SHALLOW_FILE",
        "GIT_CONFIG",
        "GIT_CONFIG_COUNT",
        "GIT_CONFIG_PARAMETERS",
        "GIT_PREFIX",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
    ] {
        command.env_remove(name);
    }
}

fn run_limit(root: &Path, binary: &Path, args: &[&str], limit: u64) -> Result<Vec<u8>> {
    let deadline = std::time::Instant::now() + TIMEOUT;
    let mut command = Command::new(binary);
    // Parallel fixture setup can leave a writable script descriptor in a
    // concurrent fork until it execs. Interpret generated .sh fixtures
    // through the stable shell executable instead of executing those files.
    #[cfg(test)]
    if binary
        .extension()
        .is_some_and(|extension| extension == "sh")
    {
        command = Command::new("/bin/sh");
        command.arg(binary);
    }
    command
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GH_PROMPT_DISABLED", "1")
        .env("GH_HOST", "github.com")
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if binary == Path::new("git") {
        scrub_git_environment(&mut command);
    }
    isolate(&mut command);
    let mut child = command.spawn()?;
    let stdout = child.stdout.take().ok_or("missing git stdout")?;
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout
            .take(limit + 1)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = tx.send(result);
    });
    let out = match rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now())) {
        Ok(Ok(out)) => out,
        _ => {
            stop(&mut child);
            return Err("command output unavailable or timed out".into());
        }
    };
    if out.len() > limit as usize {
        stop(&mut child);
        return Err("command output exceeded limit".into());
    }
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(format!("command failed: {status}").into());
            }
            return Ok(out);
        }
        if std::time::Instant::now() >= deadline {
            stop(&mut child);
            return Err("command exit timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let mut full = vec!["--no-replace-objects"];
    full.extend_from_slice(args);
    run(root, Path::new("git"), &full)
}

struct Discovery {
    extra: BTreeMap<PathBuf, String>,
    profile: String,
    scope: String,
    home: Option<PathBuf>,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            profile: skill_profiles::CORE.into(),
            scope: "user".into(),
            home: None,
            extra: BTreeMap::new(),
        }
    }
}

fn valid_branch(branch: &str) -> bool {
    !branch.is_empty()
        && branch.len() <= 200
        && branch.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with(['.', '-'])
                && !part.ends_with('.')
                && !part.ends_with(".lock")
                && !part.contains("..")
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
}

fn valid_scope(scope: &str) -> bool {
    !scope.is_empty()
        && scope.len() <= 32
        && scope.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

fn selection_args(args: &[std::ffi::OsString]) -> Result<(String, Discovery)> {
    let get = |index: usize, default: &str| -> Result<String> {
        match args.get(index) {
            Some(value) => Ok(value.to_str().ok_or("non-UTF-8 discovery selector")?.into()),
            None => Ok(default.into()),
        }
    };
    let branch = get(0, "main")?;
    let profile = get(1, skill_profiles::CORE)?;
    let scope = get(2, "user")?;
    if !valid_branch(&branch) || !skill_profiles::valid_name(&profile) || !valid_scope(&scope) {
        return Err("invalid release branch, profile, or discovery scope".into());
    }
    Ok((
        branch,
        Discovery {
            profile,
            scope,
            home: None,
            extra: BTreeMap::new(),
        },
    ))
}

struct Changes {
    active: Vec<String>,
    removed: Vec<String>,
}
impl Changes {
    fn names(self) -> Vec<String> {
        self.active.into_iter().chain(self.removed).collect()
    }
}
// A move within the target's effective selection still needs a fresh listing.
fn include_moves(
    previous: &BTreeMap<String, BTreeSet<String>>,
    current: &BTreeMap<String, BTreeSet<String>>,
    selected: &BTreeSet<String>,
    changed: &mut BTreeSet<String>,
) {
    for (profile, names) in current {
        for name in names.intersection(selected) {
            if !previous.get(profile).is_some_and(|old| old.contains(name)) {
                changed.insert(name.clone());
            }
        }
    }
}
fn released(
    root: &Path,
    commit: &str,
    tracking_ref: &str,
    selected_profile: &str,
) -> Result<Changes> {
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("provide the exact 40-character merged commit".into());
    }
    let resolved = git(
        root,
        &["rev-parse", "--verify", &format!("{commit}^{{commit}}")],
    )?;
    if std::str::from_utf8(&resolved)?.trim() != commit {
        return Err("merged commit identity mismatch".into());
    }
    let tip = git(root, &["show-ref", "--verify", "--hash", tracking_ref])?;
    git(
        root,
        &[
            "merge-base",
            "--is-ancestor",
            commit,
            std::str::from_utf8(&tip)?.trim(),
        ],
    )?;
    let parent = format!("{commit}^1");
    let old_profiles = skill_profiles::parse(&git(
        root,
        &["show", &format!("{parent}:{}", skill_profiles::PATH)],
    )?)?;
    let new_profiles = skill_profiles::parse(&git(
        root,
        &["show", &format!("{commit}:{}", skill_profiles::PATH)],
    )?)?;
    let skill_profiles::Changes {
        selected: new,
        added: mut selected,
        retired,
    } = skill_profiles::changes(&old_profiles, &new_profiles, selected_profile)?;
    include_moves(&old_profiles, &new_profiles, &new, &mut selected);
    let mut unprofiled = BTreeSet::new();
    let diff = git(
        root,
        &[
            "diff",
            "--name-only",
            "-z",
            "--no-renames",
            &parent,
            commit,
            "--",
            "skills",
        ],
    )?;
    for path in diff.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let path = std::str::from_utf8(path)?;
        let mut parts = path.split('/');
        if parts.next() == Some("skills") {
            if let Some(name) = parts.next() {
                if new.contains(name) {
                    selected.insert(name.to_owned());
                } else if !new_profiles.values().any(|names| names.contains(name)) {
                    unprofiled.insert(name.to_owned());
                }
            }
        }
    }
    for name in unprofiled {
        let skill = format!("skills/{name}/SKILL.md");
        let before = git(root, &["ls-tree", "-r", "-z", &parent, "--", &skill])?;
        let after = git(root, &["ls-tree", "-r", "-z", commit, "--", &skill])?;
        if before.is_empty() && !after.is_empty() {
            return Err(Unprofiled(name).into());
        }
        eprintln!("existing source-only or retired skill not in activation profile: {name}");
    }
    Ok(Changes {
        active: selected.into_iter().collect(),
        removed: retired.into_iter().collect(),
    })
}

fn committed_package(
    root: &Path,
    commit: &str,
    name: &str,
) -> Result<BTreeMap<std::path::PathBuf, Vec<u8>>> {
    let path = format!("skills/{name}/");
    let tree = git(
        root,
        &["ls-tree", "-r", "-z", "--full-tree", commit, "--", &path],
    )?;
    let mut files = BTreeMap::new();
    let mut total = 0;
    for entry in tree.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let tab = entry
            .iter()
            .position(|b| *b == b'\t')
            .ok_or("invalid git tree entry")?;
        let (header, full) = (&entry[..tab], &entry[tab + 1..]);
        let header = std::str::from_utf8(header)?;
        let mut parts = header.split(' ');
        let mode = parts.next().ok_or("missing git mode")?;
        let kind = parts.next().ok_or("missing git object kind")?;
        let oid = parts.next().ok_or("missing git object ID")?;
        if !matches!(mode, "100644" | "100755")
            || kind != "blob"
            || parts.next().is_some()
            || oid.len() != 40
            || !oid.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return Err(format!("unsupported committed package entry: {name}").into());
        }
        let full = std::str::from_utf8(full)?;
        let relative = full.strip_prefix(&path).ok_or("unexpected git tree path")?;
        let relative = std::path::PathBuf::from(relative);
        if relative.components().count() > 16 || files.len() >= 256 {
            return Err("committed skill package entry limit exceeded".into());
        }
        let bytes = git(root, &["cat-file", "blob", oid])?;
        total += bytes.len() as u64;
        if total > MAX_PACKAGE || files.insert(relative, bytes).is_some() {
            return Err("committed skill package byte limit or duplicate path".into());
        }
    }
    if !files.contains_key(Path::new("SKILL.md")) {
        return Err(format!("missing committed skill: {name}").into());
    }
    Ok(files)
}

fn package_matches_commit(root: &Path, commit: &str, installed: &Path, name: &str) -> Result<()> {
    let target =
        release::package(&installed.join(name)).map_err(|e| InventoryFailure::new(name, e))?;
    if committed_package(root, commit, name)? != target {
        return Err(
            InventoryFailure::new(name, "installed skill differs from merged commit").into(),
        );
    }
    Ok(())
}

#[derive(Debug)]
struct InventoryFailure {
    name: String,
    reason: String,
}
impl InventoryFailure {
    fn new(name: &str, reason: impl ToString) -> Self {
        Self {
            name: name.to_string(),
            reason: reason.to_string(),
        }
    }
}
impl std::fmt::Display for InventoryFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.name, self.reason)
    }
}
impl std::error::Error for InventoryFailure {}
type Bindings = BTreeMap<String, (PathBuf, String)>;
fn bind(installed: &Path, options: &Discovery, changes: &Changes) -> Result<Bindings> {
    let mut bindings = Bindings::new();
    let roots: Vec<_> = std::iter::once(installed)
        .chain(options.extra.keys().map(PathBuf::as_path))
        .collect();
    for root in &roots {
        if fs::canonicalize(root)? != *root || !root.is_dir() {
            return Err("installation root changed".into());
        }
        for name in &changes.removed {
            match fs::symlink_metadata(root.join(name)) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.into()),
                Ok(_) => {
                    return Err(
                        InventoryFailure::new(name, "retired package still installed").into(),
                    )
                }
            }
        }
    }
    for name in &changes.active {
        let package =
            release::resolve_installed(&roots, name).map_err(|e| InventoryFailure::new(name, e))?;
        let root = package.parent().ok_or("installation root missing")?;
        let scope = options.extra.get(root).unwrap_or(&options.scope);
        bindings.insert(name.clone(), (root.to_owned(), scope.clone()));
    }
    Ok(bindings)
}

struct Server {
    stderr: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    child: Child,
    lines: mpsc::Receiver<std::result::Result<Value, String>>,
    timeout: Duration,
}

impl Server {
    fn start(binary: &Path, cwd: &Path, home: Option<&Path>, timeout: Duration) -> Result<Self> {
        let mut command = Command::new(binary);
        // Keep status credentials and arbitrary parent variables out of the consumer.
        command.env_clear();
        for key in [
            "PATH",
            "HOME",
            "USER",
            "LANG",
            "LC_ALL",
            "TMPDIR",
            "CODEX_HOME",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_CACHE_HOME",
            "XDG_RUNTIME_DIR",
        ] {
            if let Some(value) = env::var_os(key) {
                command.env(key, value);
            }
        }
        if let Some(home) = home {
            command.env("CODEX_HOME", home);
        }
        command
            .current_dir(cwd)
            .args(["app-server", "--listen", "stdio://"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        isolate(&mut command);
        let mut child = command.spawn()?;
        let stdout = child.stdout.take().ok_or("missing server stdout")?;
        let mut pipe = child.stderr.take().ok_or("missing server stderr")?;
        // Never expose arbitrary child text. Drain continuously, retain only a saturated count.
        let stderr = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = stderr.clone();
        std::thread::spawn(move || {
            let mut buf = [0; 4096];
            let mut total = 0;
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 {
                    break;
                }
                total = (total + n).min(4096);
                count.store(total, std::sync::atomic::Ordering::Relaxed);
            }
        });
        let (tx, lines) = mpsc::sync_channel(8);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout.take(MAX_RESPONSE + 1));
            let mut total = 0;
            loop {
                let mut line = Vec::new();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) => break,
                    Ok(n) => {
                        total += n as u64;
                        let item = if total > MAX_RESPONSE || !line.ends_with(b"\n") {
                            Err("app-server output exceeded limit or was truncated".to_owned())
                        } else {
                            serde_json::from_slice(&line)
                                .map_err(|_| "malformed app-server JSON".to_owned())
                        };
                        let stop = item.is_err();
                        if tx.send(item).is_err() || stop {
                            break;
                        }
                    }
                    Err(_) => {
                        let _ = tx.send(Err("app-server read failed".to_owned()));
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            stderr,
            lines,
            timeout,
        })
    }

    fn send(&mut self, value: Value) -> Result<()> {
        let stdin = self.child.stdin.as_mut().ok_or("missing server stdin")?;
        let mut message = serde_json::to_vec(&value)?;
        message.push(b'\n');
        stdin
            .write_all(&message)
            .and_then(|_| stdin.flush())
            .map_err(|e| match e.kind() {
                std::io::ErrorKind::BrokenPipe => "app-server disconnected during request",
                _ => "app-server request write failed",
            })?;
        Ok(())
    }

    fn response(&self, id: u64) -> Result<Value> {
        let deadline = std::time::Instant::now() + self.timeout;
        loop {
            let remaining = deadline
                .checked_duration_since(std::time::Instant::now())
                .ok_or("app-server response timeout")?;
            let value = self.lines.recv_timeout(remaining).map_err(|e| match e {
                mpsc::RecvTimeoutError::Timeout => "app-server response timeout",
                mpsc::RecvTimeoutError::Disconnected => "app-server disconnected before response",
            })??;
            if value.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if value.get("error").is_some() {
                return Err("app-server returned an error".into());
            }
            return value
                .get("result")
                .cloned()
                .ok_or_else(|| "app-server result missing".into());
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        stop(&mut self.child);
    }
}

fn validate_listing(
    listing: &Value,
    cwd: &Path,
    bindings: &Bindings,
    removed: &[String],
) -> Result<()> {
    let rows = listing
        .get("data")
        .and_then(Value::as_array)
        .ok_or("missing listing data")?;
    let cwd = cwd.to_str().ok_or("non-UTF-8 working directory")?;
    let matches: Vec<_> = rows
        .iter()
        .filter(|r| r.get("cwd").and_then(Value::as_str) == Some(cwd))
        .collect();
    if matches.len() != 1 {
        return Err("missing or duplicate cwd listing".into());
    }
    let row = matches[0];
    if !row
        .get("errors")
        .and_then(Value::as_array)
        .ok_or("missing listing errors")?
        .is_empty()
    {
        return Err("Codex reported skill discovery errors".into());
    }
    let skills = row
        .get("skills")
        .and_then(Value::as_array)
        .ok_or("missing skill listing")?;
    for name in removed {
        for skill in skills {
            if skill
                .get("name")
                .and_then(Value::as_str)
                .ok_or("missing listed name")?
                == name
            {
                return Err(format!("retired skill still listed: {name}").into());
            }
        }
    }
    for (name, (installed, scope)) in bindings {
        let entries: Vec<_> = skills
            .iter()
            .filter(|s| s.get("name").and_then(Value::as_str) == Some(name))
            .collect();
        if entries.len() != 1 {
            return Err(format!("skill missing or ambiguous: {name}").into());
        }
        let entry = entries[0];
        if entry.get("enabled").and_then(Value::as_bool) != Some(true)
            || entry.get("scope").and_then(Value::as_str) != Some(scope)
        {
            return Err(format!("skill not enabled in requested scope {scope}: {name}").into());
        }
        let path = entry
            .get("path")
            .and_then(Value::as_str)
            .ok_or("missing discovered path")?;
        let expected = fs::canonicalize(installed.join(name).join("SKILL.md"))?;
        if fs::canonicalize(path)? != expected {
            return Err(format!("unexpected skill path: {name}").into());
        }
    }
    Ok(())
}

fn check(
    root: &Path,
    commit: &str,
    cwd: &Path,
    installed: &Path,
    binary: &Path,
    timeout: Duration,
    tracking_ref: &str,
    options: &Discovery,
) -> Result<Vec<String>> {
    let changes = released(root, commit, tracking_ref, &options.profile)?;
    if changes.active.is_empty() && changes.removed.is_empty() {
        return Ok(vec![]);
    }
    let cwd = fs::canonicalize(cwd)?;
    let installed = fs::canonicalize(installed)?;
    let bindings = bind(&installed, options, &changes)?;
    for name in &changes.active {
        package_matches_commit(root, commit, &bindings[name].0, name)?;
    }
    discover(&cwd, &bindings, &changes.removed, binary, timeout, options)?;
    if bind(&installed, options, &changes)? != bindings {
        return Err("installation changed during discovery".into());
    }
    for name in &changes.active {
        package_matches_commit(root, commit, &bindings[name].0, name)?;
    }
    Ok(changes.names())
}

fn discover(
    cwd: &Path,
    bindings: &Bindings,
    removed: &[String],
    binary: &Path,
    timeout: Duration,
    options: &Discovery,
) -> Result<()> {
    let mut server = Server::start(binary, cwd, options.home.as_deref(), timeout)
        .map_err(|e| format!("app-server spawn: {e}"))?;
    let mut stage = "initialize";
    let result = (|| -> Result<()> {
        server.send(json!({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "harness-skill-check", "version": "1"}}}))?;
        server.response(1)?;
        stage = "skills/list";
        server.send(json!({"method": "initialized", "params": {}}))?;
        server.send(json!({
            "id": 2, "method": "skills/list", "params": {"cwds": [cwd], "forceReload": true}
        }))?;
        let listing = server.response(2)?;
        stage = "listing validation";
        validate_listing(&listing, cwd, bindings, removed)
    })();
    result.map_err(|e| {
        format!(
            "{stage}: {e} (stderr bytes capped at 4096: {})",
            server.stderr.load(std::sync::atomic::Ordering::Relaxed)
        )
        .into()
    })
}

fn main() {
    let args: Vec<_> = env::args_os().collect();
    #[cfg(unix)]
    if args.len() == 4 && args[1] == "configured-check" {
        match monitor::configured_check(
            Path::new(&args[2]),
            &args[3].to_string_lossy(),
            Path::new("codex"),
            Path::new("gh"),
        ) {
            Ok(names) => println!("verified changes: {names:?}"),
            Err(e) => {
                eprintln!("local discovery unverified: {e}");
                std::process::exit(1)
            }
        }
        return;
    }
    #[cfg(unix)]
    if args.len() == 3 && args[1] == "monitor" {
        if let Err(e) = monitor::tick(Path::new(&args[2]), Path::new("codex"), Path::new("gh")) {
            eprintln!("monitor incomplete: {e}");
            std::process::exit(1);
        }
        return;
    }
    #[cfg(unix)]
    if (6..=9).contains(&args.len()) && args[1] == "remote-check" {
        let repo = args[2].to_string_lossy();
        let commit = args[3].to_string_lossy();
        let result = (|| -> Result<Vec<String>> {
            if !remote::valid_repo(&repo) {
                return Err("invalid repository".into());
            }
            let host_cwd = env::current_dir()?;
            let api = remote::Client::new(Path::new("gh"), &repo, &host_cwd);
            let (branch, options) = selection_args(&args[6..])?;
            let head = api.head(&branch)?;
            api.next(&commit, &head)?;
            api.check(
                &commit,
                &head,
                Path::new(&args[4]),
                Path::new(&args[5]),
                Path::new("codex"),
                &options,
            )
        })();
        match result {
            Ok(names) if names.is_empty() => {
                println!("no changed skill packages in the selected profile")
            }
            Ok(names) => println!("local discovery verified: {}", names.join(", ")),
            Err(e) => {
                eprintln!("local discovery not verified: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    if !(5..=9).contains(&args.len()) || args[1] == "remote-check" {
        eprintln!("usage: harness-skill-discovery [remote-check] REPO MERGED_COMMIT CWD INSTALLED_SKILLS_ROOT [BRANCH [PROFILE [SCOPE [TRACKING_REMOTE]]]]");
        std::process::exit(2);
    }
    let commit = args[2].to_string_lossy();
    match selection_args(&args[5..args.len().min(8)]).and_then(|(branch, options)| {
        let remote = match args.get(8) {
            Some(value) => value.to_str().ok_or("non-UTF-8 tracking remote")?,
            None => "origin",
        };
        if !valid_branch(remote) {
            return Err("invalid tracking remote".into());
        }
        check(
            Path::new(&args[1]),
            &commit,
            Path::new(&args[3]),
            Path::new(&args[4]),
            Path::new("codex"),
            TIMEOUT,
            &format!("refs/remotes/{remote}/{branch}"),
            &options,
        )
    }) {
        Ok(names) if names.is_empty() => {
            println!("no changed skill packages in the selected profile")
        }
        Ok(names) => println!("local discovery verified: {}", names.join(", ")),
        Err(e) => {
            eprintln!("local discovery not verified: {e}");
            std::process::exit(1);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::{
        os::unix::fs::PermissionsExt,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Fixture {
        root: PathBuf,
        commit: String,
        installed: PathBuf,
        binary: PathBuf,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }
    fn run_git(root: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_owned()
    }
    fn fixture() -> Fixture {
        let root = env::temp_dir().join(format!(
            "harness-skill-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        fs::create_dir(&root).unwrap();
        run_git(&root, &["init", "-q"]);
        run_git(&root, &["config", "user.name", "Fixture"]);
        run_git(&root, &["config", "user.email", "fixture@example.invalid"]);
        fs::create_dir_all(root.join("contracts")).unwrap();
        fs::write(root.join("contracts/skill-activation.txt"), "old\n").unwrap();
        run_git(&root, &["add", "."]);
        run_git(&root, &["commit", "-qm", "base"]);
        fs::write(root.join("contracts/skill-activation.txt"), "old\nnew\n").unwrap();
        fs::create_dir_all(root.join("skills/new")).unwrap();
        fs::write(
            root.join("skills/new/SKILL.md"),
            "---\nname: new\ndescription: test\n---\n",
        )
        .unwrap();
        run_git(&root, &["add", "."]);
        run_git(&root, &["commit", "-qm", "release"]);
        let commit = run_git(&root, &["rev-parse", "HEAD"]);
        run_git(&root, &["update-ref", "refs/remotes/origin/main", &commit]);
        let installed = root.join("installed");
        fs::create_dir_all(installed.join("new")).unwrap();
        fs::copy(
            root.join("skills/new/SKILL.md"),
            installed.join("new/SKILL.md"),
        )
        .unwrap();
        let binary = root.join("fake-codex");
        Fixture {
            root,
            commit,
            installed,
            binary,
        }
    }
    fn fake(f: &Fixture, outcome: &str) {
        let path = f.installed.join("new/SKILL.md");
        let mut skills = vec![json!({"name":"new","path":path,"enabled":true,"scope":"user"})];
        let mut errors = vec![];
        match outcome {
            "missing" => skills.clear(),
            "disabled" => skills[0]["enabled"] = json!(false),
            "duplicate" => skills.push(skills[0].clone()),
            "wrong-path" => skills[0]["path"] = json!(f.root.join("skills/new/SKILL.md")),
            "wrong-scope" => skills[0]["scope"] = json!("repo"),
            "errors" => errors.push(json!({"path":"x","message":"failed"})),
            _ => (),
        }
        let response =
            json!({"id":2,"result":{"data":[{"cwd":f.root,"errors":errors,"skills":skills}]}})
                .to_string();
        let script = match outcome {
            "malformed" => "#!/bin/sh\nread x\nprintf 'not-json\\n'\n".to_owned(),
            "timeout" => "#!/bin/sh\nread x\nexec sleep 5\n".to_owned(),
            _ => format!("#!/bin/sh\nread x\nprintf '%s\\n' '{{\"id\":1,\"result\":{{}}}}'\nread x\nread x\nprintf '%s\\n' '{}'\n", response),
        };
        let guard="#!/bin/sh\n[ -z \"${GH_TOKEN+x}${GITHUB_TOKEN+x}${STATUS_CREDENTIAL+x}\" ] || exit 99\n";
        let script = script.replacen("#!/bin/sh\n", guard, 1);
        fs::write(&f.binary, script).unwrap();
        fs::set_permissions(&f.binary, fs::Permissions::from_mode(0o700)).unwrap();
    }
    fn execute(f: &Fixture) -> Result<Vec<String>> {
        check(
            &f.root,
            &f.commit,
            &f.root,
            &f.installed,
            &f.binary,
            Duration::from_millis(500),
            "refs/remotes/origin/main",
            &Discovery::default(),
        )
    }

    #[test]
    fn diagnostic_stages_and_sanitized_stderr() {
        let f = fixture();
        fake(&f, "timeout");
        assert!(execute(&f)
            .unwrap_err()
            .to_string()
            .contains("initialize: app-server response timeout"));
        for (prefix, stage) in [
            ("", "initialize"),
            (
                "echo '{\"id\":1,\"result\":{}}'\nread x\nread x",
                "skills/list",
            ),
        ] {
            fs::write(
                &f.binary,
                format!("#!/bin/sh\nread x\n{prefix}\nprintf 'private-data' >&2\nexit 9\n"),
            )
            .unwrap();
            let error = execute(&f).unwrap_err().to_string();
            assert!(
                error.contains(stage)
                    && error.contains("disconnected")
                    && !error.contains("private-data")
                    && !error.contains("timeout"),
                "{error}"
            );
        }
    }
    #[test]
    fn profile_only_retirement_requires_absence() {
        let f = fixture();
        fs::write(f.root.join(skill_profiles::PATH), "old\n").unwrap();
        run_git(&f.root, &["add", skill_profiles::PATH]);
        run_git(&f.root, &["commit", "-qm", "retire"]);
        let commit = run_git(&f.root, &["rev-parse", "HEAD"]);
        run_git(
            &f.root,
            &["update-ref", "refs/remotes/origin/main", &commit],
        );
        let run = || {
            check(
                &f.root,
                &commit,
                &f.root,
                &f.installed,
                &f.binary,
                TIMEOUT,
                "refs/remotes/origin/main",
                &Discovery::default(),
            )
        };
        fake(&f, "ok");
        assert!(run().unwrap_err().to_string().contains("still installed"));
        fs::rename(f.installed.join("new"), f.root.join("retired")).unwrap();
        assert!(run().unwrap_err().to_string().contains("still listed"));
        fake(&f, "missing");
        assert_eq!(run().unwrap(), ["new"]);
    }
    #[test]
    fn move_inside_effective_profile_requires_a_fresh_check() {
        let f = fixture();
        fs::write(f.root.join(skill_profiles::PATH), "old\n[project]\nnew\n").unwrap();
        run_git(&f.root, &["add", skill_profiles::PATH]);
        run_git(&f.root, &["commit", "-qm", "move"]);
        let commit = run_git(&f.root, &["rev-parse", "HEAD"]);
        let tracking = "refs/remotes/origin/main";
        run_git(&f.root, &["update-ref", tracking, &commit]);
        assert_eq!(
            released(&f.root, &commit, tracking, "project")
                .unwrap()
                .active,
            ["new"]
        );
        assert_eq!(
            released(&f.root, &commit, tracking, "core")
                .unwrap()
                .removed,
            ["new"]
        );
    }
    #[test]
    fn release_detects_package_and_validates_fresh_listing() {
        let f = fixture();
        fake(&f, "ok");
        assert_eq!(execute(&f).unwrap(), vec!["new"]);
    }

    #[test]
    fn missing_disabled_duplicate_wrong_path_and_discovery_errors_fail() {
        for outcome in [
            "missing",
            "disabled",
            "duplicate",
            "wrong-path",
            "wrong-scope",
            "errors",
            "malformed",
            "timeout",
        ] {
            let f = fixture();
            fake(&f, outcome);
            assert!(execute(&f).is_err(), "{outcome}");
        }
    }

    #[test]
    fn missing_stale_and_extra_installed_packages_fail() {
        let f = fixture();
        fake(&f, "ok");
        fs::remove_file(f.installed.join("new/SKILL.md")).unwrap();
        assert!(execute(&f).is_err());
        fs::write(f.installed.join("new/SKILL.md"), "stale").unwrap();
        assert!(execute(&f).is_err());
        fs::copy(
            f.root.join("skills/new/SKILL.md"),
            f.installed.join("new/SKILL.md"),
        )
        .unwrap();
        fs::write(f.installed.join("new/extra"), "extra").unwrap();
        assert!(execute(&f).is_err());
        fs::remove_file(f.installed.join("new/extra")).unwrap();
        fs::write(f.root.join("skills/new/SKILL.md"), "dirty").unwrap();
        assert_eq!(execute(&f).unwrap(), vec!["new"]);
        fs::write(f.root.join("skills/new/untracked"), "extra").unwrap();
        assert_eq!(execute(&f).unwrap(), vec!["new"]);
    }

    #[test]
    fn rejects_unrelated_main_and_invalid_commit() {
        let f = fixture();
        fake(&f, "ok");
        assert!(check(
            &f.root,
            "not-a-commit",
            &f.root,
            &f.installed,
            &f.binary,
            Duration::from_millis(500),
            "refs/remotes/origin/main",
            &Discovery::default(),
        )
        .is_err());
        let parent = run_git(&f.root, &["rev-parse", "HEAD^1"]);
        run_git(
            &f.root,
            &["update-ref", "refs/remotes/origin/main", &parent],
        );
        assert!(execute(&f).is_err());
    }

    #[test]
    fn unchanged_release_does_not_require_codex() {
        let f = fixture();
        fs::write(f.root.join("note"), "not a skill").unwrap();
        run_git(&f.root, &["add", "note"]);
        run_git(&f.root, &["commit", "-qm", "documentation"]);
        let commit = run_git(&f.root, &["rev-parse", "HEAD"]);
        run_git(
            &f.root,
            &["update-ref", "refs/remotes/origin/main", &commit],
        );
        assert!(check(
            &f.root,
            &commit,
            &f.root,
            &f.root.join("missing-skills"),
            &f.binary,
            Duration::from_millis(500),
            "refs/remotes/origin/main",
            &Discovery::default(),
        )
        .unwrap()
        .is_empty());
    }

    #[test]
    fn project_changes_are_visible_only_to_opted_in_discovery() {
        let f = fixture();
        fs::write(
            f.root.join(skill_profiles::PATH),
            "old\nnew\n[project]\nbound\n",
        )
        .unwrap();
        fs::create_dir(f.root.join("skills/bound")).unwrap();
        fs::write(f.root.join("skills/bound/SKILL.md"), "bound skill").unwrap();
        run_git(&f.root, &["add", "."]);
        run_git(&f.root, &["commit", "-qm", "project skill"]);
        let commit = run_git(&f.root, &["rev-parse", "HEAD"]);
        let tracking = "refs/remotes/other/release/next";
        run_git(&f.root, &["update-ref", tracking, &commit]);
        assert!(released(&f.root, &commit, tracking, "core")
            .unwrap()
            .names()
            .is_empty());
        assert_eq!(
            released(&f.root, &commit, tracking, "project")
                .unwrap()
                .names(),
            ["bound"]
        );
        assert!(released(&f.root, &commit, "refs/remotes/origin/main", "project").is_err());
    }
}
