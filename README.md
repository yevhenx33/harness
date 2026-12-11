# Harness

Harness is the source-controlled operating policy and skill library for agent
work. [AGENTS.md](AGENTS.md) governs commitments, authority, hygiene, service
boundaries, verification, delivery, and recovery. Skills provide task-specific
methods. Project repositories and runtimes own their state and direct oracles.

## Operating model

```text
concrete outcome and authority
  -> outcome-first structural design
  -> incremental-first execution at the owner
  -> integration/invariant verification and scoped performance evidence
  -> two completion passes
  -> authorized delivery and cleanup
```

Prefer sustainable structural solutions over small patches that preserve the
cause. Use keyed/event-driven updates and bound full fallbacks. Prefer isolated
microservices without fragmenting coherent responsibilities. Use one agent;
independent tool calls may run concurrently within the task budget.

Reports start with TLDR and concrete measured before/after/target where available.
Estimates and unavailable values remain explicit. A proposal, passing package
check, merged source, installed package, and observed runtime outcome are distinct.

## Source ownership and installation

| Component | Owner and boundary |
|---|---|
| [AGENTS.md](AGENTS.md) | Shared operating rules; current snapshot must match byte for byte |
| [Policy history](agents/README.md) | Immutable sequential releases with recorded digests |
| [Skills](skills/) | Domain methods and selectively loaded references |
| [Blueprint catalog](docs/blueprints/README.md) | Concise retrieval descriptions and source provenance; external documents remain independently owned |
| [Decisions](docs/decisions/README.md) and [evaluations](docs/evaluations/) | Historical rationale and scoped evidence, not release or activation authority |
| [Canonical verifier](scripts/verify_harness.py) | Policy, release, package, and regression checks; not proof of downstream behavioral improvement |
| Git and pull requests | Source admission and change review |
| Tasks and project systems | Outcome evidence, unfinished obligations, runtime and recovery ownership |

The repository is the release source. Editing it does not automatically authorize
updating user-level skills or activating a policy in another checkout. Before
editing a checkout referenced by global policy links, inspect those links; prepare
unreleased changes in an isolated checkout when activation is excluded.

Presence in `skills/` proves tracked source, not installation or discovery. Check
an existing skill directory against an accepted checkout and the
[activation profiles](contracts/skill-activation.txt).

```sh
rustc --edition=2021 scripts/verify_release.rs -o /tmp/harness-release-guard
/tmp/harness-release-guard activation "$PWD" "$INSTALLED_SKILLS_ROOT"
/tmp/harness-release-guard activation "$PWD" "$INSTALLED_SKILLS_ROOT" project
```

The default `core` profile covers the portable packages. Select `project` explicitly
to include the three packages bound to external project code or libraries. The
verifier checks source integrity for both profiles and compares complete packages
for the selected installation, including metadata and references. It rejects
missing/extra/changed files; it does not install packages or prove session reload.
Walks are bounded to 256 entries, 16 path levels, and 16 MiB per package; nested
symlinks are rejected. A fresh consumer check establishes discovery. Activation
and behavioral qualification remain separate from source admission.

For explicitly authorized repository-scoped discovery, expose the library under
`.agents/skills` using the host's supported skill discovery mechanism. Preserve
existing links and independently installed skills. An existing session may need
reload; do not claim that source edits changed its instructions.

### Local discovery after a skill release

The optional GitHub and Codex monitor observes each new commit on its configured
branch. It checks changes to the selected profile against merged GitHub objects
and a fresh listing for the configured working directory, Codex home, and scope.
The GitHub status context and private checkpoint share the target identity, so
two targets can report independently on the same commit. A new skill omitted
from every activation profile fails the check.

The [systemd templates](tools/skill-discovery/systemd/) and example configuration
are not installed or enabled by a source change. Activation requires explicit
authority and a reviewed deployment; see the [runbook](tools/skill-discovery/OPERATIONS.md).
The timer polls every five minutes while the host is running. It checkpoints the
last verified status and catches up in first-parent order after outages, with at
most two new commits and one failed retry per run. Failures remain on GitHub and
are retried after installation is fixed. A full pending queue, changed history,
rate limit, unavailable GitHub, or unavailable host is reported or held; no status
can be published during an outage. Monitor freshness and logs separately.

For a manual read-only check, substitute the exact 40-character merge commit,
the working directory where the skill should appear, and the installed root:

```sh
CARGO_TARGET_DIR=/tmp/harness-skill-discovery-build cargo run --locked \
  --manifest-path tools/skill-discovery/Cargo.toml -- \
  remote-check OWNER/REPOSITORY MERGED_COMMIT "$DISCOVERY_CWD" "$INSTALLED_SKILLS_ROOT" RELEASE_BRANCH core user
```

Manual discovery defaults to `main`, `core`, and `user`. Run it with the selected
`CODEX_HOME`. For a local Git source, replace `remote-check OWNER/REPOSITORY` with
the checkout path and optionally append its tracking remote after the scope.

The tool compares first-parent skill trees and profiles, checks complete installed
packages against immutable merged GitHub objects, then queries a fresh `codex
app-server` `skills/list` with `forceReload`. Missing, stale, disabled, duplicate,
wrong-path, unavailable, or malformed results fail. It does not install or enable
anything and does not execute code from the monitored repository.
The Cargo target is a reusable disposable build cache; retire it when no build
uses it and it is no longer needed. A local pass proves a fresh app-server listing
for the selected host and cwd, not that an already-open desktop selector refreshed.

This is a post-merge host check, not a pre-merge GitHub-hosted gate. Source merge,
installation, local discovery, and UI refresh remain separate outcomes. If local
verification fails, report the missing gate and next action; do not claim the
skill is usable locally or silently install it.

## Skill selection

Use the narrowest method that changes the task's decisions. Shared rules live in
AGENTS.md rather than being copied into every skill. Descriptions select skills;
references supply conditional detail.

| Skill | Method |
|---|---|
| [read](skills/read/SKILL.md), [map](skills/map/SKILL.md) | Read-only investigation, owners, flows and evidence |
| [backlog](skills/backlog/SKILL.md) | Read-only feature summary with a title and three short bullets |
| [board](skills/board/SKILL.md) | Owner-based tasks with scoped writes, acceptance checks, and dispatch order |
| [untangle](skills/untangle/SKILL.md) | Read-only investigation of coupling and change propagation |
| [clean](skills/clean/SKILL.md) | Clutter inventory, protected-state checks, and authorized retirement |
| [architecture](skills/architecture/SKILL.md), [contract](skills/contract/SKILL.md) | Outcome-first design, service ownership and public interfaces |
| [implementation-slice](skills/implementation-slice/SKILL.md) | Owner-level implementation, integration/invariant checks and delivery |
| [dst](skills/dst/SKILL.md) | Deterministic simulation for stateful changes where failure ordering matters |
| [budget](skills/budget/SKILL.md), [latency-optimization](skills/latency-optimization/SKILL.md), [me](skills/me/SKILL.md) | Resource budgets, question-driven profiling and authorized bounded observation |
| [current-history-delta](skills/current-history-delta/SKILL.md) | Incremental current/history/tail transport and retention |
| [github](skills/github/SKILL.md) | Repository identity, PR admission, release and worktree cleanup |
| [structural-factorization](skills/structural-factorization/SKILL.md), [atomic-inversion-brutalism](skills/atomic-inversion-brutalism/SKILL.md), [solve-from-first-principles](skills/solve-from-first-principles/SKILL.md) | Structural alternatives, owning mechanisms and falsification |
| [rubik](skills/rubik/SKILL.md) | Challenge assumptions and combine structural rotations to remove performance blockers |
| [anchor-rpc-witness](skills/anchor-rpc-witness/SKILL.md) | Same-block independent witnesses |
| [deep-review](skills/deep-review/SKILL.md) | Single-agent document coverage, challenge and global consistency |
| [scrutiny](skills/scrutiny/SKILL.md) | Explicitly invoked audit with a required duration and objective |
| [effective-writing](skills/effective-writing/SKILL.md), [audience-expertise](skills/audience-expertise/SKILL.md), [attention-weighted-narrative](skills/attention-weighted-narrative/SKILL.md), [experience-backward-product-design](skills/experience-backward-product-design/SKILL.md) | Writing, audience, narrative and product methods |
| [blueprint-methods](skills/blueprint-methods/SKILL.md), [montecarlo](skills/montecarlo/SKILL.md) | Relevant mechanisms and bounded scenario models |
| [tiered-reasoning](skills/tiered-reasoning/SKILL.md) | Explicit T0-T3 effort and single-agent hypothesis comparison |
| [ns](skills/ns/SKILL.md) | Explicitly requested next prompt; never executes it |
| [rotate](skills/rotate/SKILL.md) | Fresh coordination chat, verified handoff, and authorized sidebar changes |

## Blueprint retrieval

Search [catalog descriptions](docs/blueprints/README.md) for problem shape,
mechanism, and constraints before opening relevant source sections. The owning
library is `/home/ubuntu/blueprints`; Harness does not copy or modify its documents.
Descriptions and digests are retrieval/provenance evidence, not proof that a
mechanism is effective in the current task.

Refresh the existing catalog only when maintaining its source inventory or descriptions:

```sh
python3 scripts/blueprint_catalog.py --source /home/ubuntu/blueprints --refresh
```

Run without `--refresh` to audit current source parity. An unavailable or changed
source fails explicitly. CI verifies the retained manifest/rendering, not current
external freshness. Preserve dirty/untracked source status and do not publish
private source content as an incidental library update.

## Verification and policy release

Requirements: Python 3.11, Rust 1.75+, and Git history.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 scripts/verify_harness.py
```

The verifier builds Rust gates/tests outside the checkout, verifies policy history,
checks profiled skill sources, and runs regression checks. `HARNESS_RELEASE_BASE`
defaults locally to `main`; CI supplies the PR base or previous push commit with
full history. Unavailable or unrelated baselines fail. Installed-package parity
uses the separate activation check above.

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

The [focused v024 comparison](docs/evaluations/v024-focused-comparison.md) records
source findings, executable regressions, and a completed six-case decision
comparison, with its limits. The earlier [comparison plan](docs/evaluations/v024-comparison-plan.md) is an
unexecuted proposal; its twelve-trial procedure is not itself a release requirement.

## Local evidence diagnostics

The [Harness evidence tool](tools/harness-evidence/README.md) compares expected
test cases with observed run evidence and scans a supplied archive manifest.
The same report-only check accepts structured evidence from any test runner.
Archive output covers readable inputs, recorded skill events, physical allocation,
and declared fork and backup dependencies. It is input to the cleanup review.
The canonical verifier runs both diagnostics' fixture tests.

## Scoped Git sync diagnostic

[The sync contract](contracts/sync-assessment.json), [schema](schemas/sync-receipt.schema.json),
and [assessment tool](scripts/run_sync_assessment.py) support a bounded read-only
comparison of a checkout with its remote branch.

```sh
python3 scripts/run_sync_assessment.py --root "$CHECKOUT" --remote upstream --branch release/next
```

The checkout must be on the selected branch. If the live remote moved and its
commit is unavailable through the matching tracking ref, the ancestry comparison
is inconclusive. `--verify-policy` opts into Harness-specific policy verification.
`--codex /path/to/codex` opts into a second read-only assessment when the branches
have diverged. Both assessments use the same checkout, remote and branch. The
host checks the returned target and both commits before accepting the receipt.

The [Python](scripts/serve_sync_status.py) and [Rust](scripts/serve_sync_status.rs)
status servers are experimental reference tools. Each requires an explicit
`--root` and holds results for that checkout, remote and branch in its own
process. The Rust server accepts `--assessment-script` when launched outside the
Harness source directory. Give each server process its own socket.

## License

Licensed under the [Apache License 2.0](LICENSE).
