# Verification and policy release

Run from the root of a full Git clone on Linux with Python 3.11, Rust 1.75+,
Cargo, a C compiler, GNU `timeout` and `jq`. Cargo may need network access
to download locked dependencies. The [quickstart](../README.md#quickstart)
needs only Git and Python.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 scripts/verify_harness.py
```

For a focused catalog check, run `python3 -B -m unittest discover -s tests -p "test_*catalog.py"`.
The full command also runs the locked Cargo workspace packages with two build jobs.

The verifier discards its build directory after each run. To reduce work on
single-use builds, Cargo tests omit debug symbols and incremental artifacts
by default. Assertions and overflow checks stay enabled. To restore source
locations in backtraces and incremental compilation for one run, use

```sh
CARGO_PROFILE_TEST_DEBUG=2 CARGO_PROFILE_TEST_INCREMENTAL=true \
  python3 -B scripts/verify_harness.py
```

The [build comparison](evaluations/verification-performance.md) predates the
additional release tests. Warm runs with reused build outputs gave mixed results.

The verifier builds Rust gates/tests outside the checkout, verifies policy history,
checks profiled skill sources, and runs regression checks. `HARNESS_RELEASE_BASE`
defaults locally to `main`; CI supplies the PR base or previous push commit with
full history. Unavailable or unrelated baselines fail. Installed-package parity
uses the separate [activation check](installation.md).

If `main` is missing locally, set `HARNESS_RELEASE_BASE` to the trusted base
commit for the change. Verify it is present and an ancestor of `HEAD`. A ZIP
archive lacks this history. If the check fails, inspect the failing step
before changing the base.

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

The [E-02 plan](evaluations/methods-e02-plan.md) and [results](evaluations/methods-e02-results.md)
cover written decisions using guidance from `39d9d62` and `ac2cafd`.
The study excludes skill discovery, implementation and deployed behavior.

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
