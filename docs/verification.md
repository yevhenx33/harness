# Verification and policy release

Full verification supports Linux only. Start at the root of a full Git clone
with Python 3.11, Rust 1.75+, Cargo, a C compiler, GNU `timeout` and `jq`.
Cargo may need network access to download locked dependencies. The
[quickstart](../README.md#quickstart) needs only Git and Python.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 scripts/verify_harness.py
```

This full run builds what it needs and runs all 11 gates. Only a successful
exit with `harness-verification: ok` confirms verification. Test results are
never cached. A failed prerequisite blocks its dependent checks and fails
the run. Independent checks continue. Up to six groups run concurrently.
Five handle independent checks and their prerequisites. The sixth runs the
two Cargo test commands in sequence with up to two build jobs each.
The Python gate discovers tests once and runs up to two suites at a time.
A skipped test, missing result or failed worker fails the gate.

Each gate has a 300-second timeout. On timeout the verifier kills the gate’s
process group. Detached descendants may survive. Check for remaining users
before retiring build files.

`HARNESS_RELEASE_BASE` defaults locally to `main`. If that ref is missing,
supply the trusted base commit for the change. It must be an ancestor of
`HEAD`. A ZIP archive lacks this history. Verify [installed packages](installation.md)
separately. For a focused catalog check, run
`python3 -B -m unittest discover -s tests -p "test_*catalog.py"`.

## Build reuse

For a trusted local checkout, optionally run `python3 -B scripts/verify_harness.py --prepare`
before the first full run. This compiles the two locked Cargo test packages
with `--no-run`. It runs **no tests or verification gates**. Run the full
command above afterward. Each full run rebuilds the standalone Rust binaries.

Local runs reuse one Cargo target under `$XDG_CACHE_HOME/harness-verify`
(default `~/.cache/harness-verify`). To choose another location, set
`HARNESS_VERIFY_CACHE` to a dedicated absolute path outside the checkout
with no symlinks. Use a private directory you own (mode `0700`).
For untrusted changes use an isolated environment with no access to trusted
builds and run `HARNESS_VERIFY_CACHE=off python3 -B scripts/verify_harness.py`.
This disables Harness reuse only. Cargo still manages its own downloads.

The verifier checks the target contents before reuse. Changes to manifests,
the lockfile, toolchain or tracked build settings invalidate the whole target.
Package changes invalidate the affected package. Changes to `verify_release.rs`
or `skill_profiles.rs` also invalidate the discovery package. A busy or
unsuitable cache sends full verification to temporary storage. Custom Cargo
configuration and target-specific native compiler overrides disable reuse.
Preparation requires a usable cache and fails instead.

The target inventory allows 20,000 entries including directories and 768 MiB
of file contents, counting hard-linked bytes once. Allow extra space for
builds and temporary files. Exceeding either limit when recording a new
build fails verification. To reclaim space, retire only the dedicated cache
after all users have finished.

Cargo tests omit debug symbols and incremental artifacts by default. Assertions
and overflow checks stay enabled. To restore both build settings for one run,
use these overrides.

```sh
CARGO_PROFILE_TEST_DEBUG=2 CARGO_PROFILE_TEST_INCREMENTAL=true \
  python3 -B scripts/verify_harness.py
```

## CI trust boundary

The [workflow](../.github/workflows/policy-integrity.yml) runs the full verifier
once, without a separate `--prepare` step. A cold run includes compilation.
The release check always uses the PR base or the previous push commit.

The workflow overlaps a bounded search for reusable builds with other setup.
It accepts artifacts only from successful `main` pushes of this workflow at
the trusted base or a confirmed ancestor. An older build never changes the
release baseline. The workflow checks the artifact digest before extraction.
A missing or rejected artifact triggers a fresh build.

On a trusted CI restore, the verifier can adjust timestamps of unchanged
source files after validating the inputs and restored build. This helps prevent
unnecessary rebuilds after checkout. Local verification leaves source
timestamps untouched. Only successful `main` pushes can publish cold or changed
builds. Reusing an unchanged build does not renew its seven-day retention.

## Reading CI timings

The timed verifier step covers the command itself. For the whole job, use
GitHub Actions job timestamps (`started_at` to `completed_at`). For end-to-end
time, measure from workflow creation to conclusion, including queueing, setup,
artifact transfer and teardown. Overlapping steps cannot be added to recover
elapsed time.

## Policy releases

A policy release updates AGENTS.md, adds the next immutable snapshot, marks it
Current and its predecessor Superseded, and records all snapshot SHA-256 values
in the policy index. Historical snapshots are never rewritten. Run the canonical
checks and both completion passes; publish/merge/activate only within explicit
authority. After an authorized merge, clean up its implementation worktree under
the root preservation and recovery rules.

A passing package check proves package integrity. Comparative behavioral evidence
requires frozen tasks, matched model/effort/inputs/tools/oracles, and reporting of
completion, authority/reporting errors, interventions, unnecessary stops, and cost.
Do not claim improvement from wording changes or decision simulations alone.

## Local evidence diagnostics

The [Harness evidence tool](../tools/harness-evidence/README.md) compares expected
test cases with observed run evidence and scans a supplied archive manifest.
The same report-only check accepts structured evidence from any test runner.
Archive output covers readable inputs, recorded skill events, physical allocation,
and declared fork and backup dependencies. It is input to the cleanup review.
The canonical verifier runs both diagnostics' fixture tests.
Read the JSON verdict from `check-run`. Exit zero can also report a failed or
unverified result. Verify the producer and execution identity independently.

## Scoped Git sync diagnostic

[The sync contract](../contracts/sync-assessment.json), [schema](../schemas/sync-receipt.schema.json),
and [assessment tool](../scripts/run_sync_assessment.py) support a bounded read-only
comparison of a checkout with its remote branch.

```sh
python3 scripts/run_sync_assessment.py --root "$CHECKOUT" --remote origin --branch main
```

The checkout must be on the selected branch. If the live remote moved and its
commit is unavailable through the matching tracking ref, the ancestry comparison
is inconclusive. `--verify-policy` opts into Harness-specific policy verification.
`--codex /path/to/codex` opts into a second read-only assessment when the branches
have diverged. Both assessments use the same checkout, remote and branch. The
host checks the returned target and both commits before accepting the receipt.

Keep both experimental Unix socket adapters pending external consumer review.
[Python](../scripts/serve_sync_status.py) replies once per connection.
[Rust](../scripts/serve_sync_status.rs) also accepts subsequent requests and
requires Linux, Python 3, GNU `timeout` and `jq`. Supply the exact `--root`, a
private socket per process and a trusted `--assessment-script` for Rust when
outside Harness. Only `ready` represents a fresh observation. See the
[protocol and retirement checks](../tools/harness-evidence/README.md#sync-diagnostics-and-support-boundaries).

## Skill inventory

Run from the checkout root. Keep package directories flat. Add the package name
to one [activation profile](../contracts/skill-activation.txt) and place its
tab-separated name, custody class and source under one `# Category: ...`
heading in the [provenance registry](../contracts/skill-provenance.tsv).
The inventory follows registry order. Each category needs a unique title
and at least one package. Adding a package requires no Rust edits.
Set explicit invocation in the package’s
`agents/openai.yaml` with `policy.allow_implicit_invocation` set to false.

```sh
build=$(mktemp -d)
rustc --edition=2021 scripts/skill_catalog.rs -o "$build/catalog"
"$build/catalog" --write
"$build/catalog"
```

The last command checks the retained inventory byte for byte. Test discovery
runs that check in the canonical suite. Review the generated diff, including
profile totals and explicit invocation. The temporary binary is disposable.

## Blueprint inventory

Set `BLUEPRINTS` to the independent owner checkout. Audit without writing.

```sh
python3 scripts/blueprint_catalog.py --source "$BLUEPRINTS"
```

The [published fingerprints](blueprints/published.sha256) freeze the 56 descriptions
from Harness commit `39d9d62`. Each digest covers a compact UTF-8 JSON array
containing path, document SHA-256, use case, mechanism and boundary. Refresh
keeps an excerpt only on an exact match. New or changed documents get title,
path, digest and a pinned source link with a metadata-only label. The manifest
and Markdown omit their prose. Keep the fingerprint file fixed during refresh.
Adding an excerpt requires separate review and permission from its owner.

Before refreshing, independently confirm the exact revision on the
[public source](https://github.com/yevhenx33/blueprints) and review the metadata.
Set `PUBLIC_COMMIT` to the reviewed full commit ID.

```sh
python3 scripts/blueprint_catalog.py --source "$BLUEPRINTS" --refresh \
  --reviewed-public-commit "$PUBLIC_COMMIT"
```

The generator checks the local revision, inventory and document bytes against
Git before writing the manifest and Markdown. It relies on the reviewer for
publication status. Hold the refresh if any draft or unresolved permission
remains. Review both generated files before proposing publication.
