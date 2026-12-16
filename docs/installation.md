# Installation and discovery

The repository is the release source. Editing it does not automatically authorize
updating user-level skills or activating a policy in another checkout. Before
editing a checkout referenced by global policy links, inspect those links; prepare
unreleased changes in an isolated checkout when activation is excluded.

The `core` profile selects 32 packages. Both optional profiles extend core.
`project` adds three packages for 35 total. `cloudflare` adds nine for 41 total.
Select one profile for each check.

Choose a profile from the [inventory](skills.md). With installation authority,
use your host’s skill installer to place each selected package directory,
including its references and metadata, under the intended skills root.
Record the previous version and preserve local changes before replacement.
If parity fails, hold activation and restore affected packages under the
agreed recovery plan. Set `INSTALLED_SKILLS_ROOT` to the absolute directory
containing the installed packages. Run checks from the accepted checkout.

Presence in `skills/` proves tracked source, not installation or discovery. Check
an existing skill directory against an accepted checkout and the
[activation profiles](../contracts/skill-activation.txt).

```sh
build=$(mktemp -d)
rustc --edition=2021 scripts/verify_release.rs -o "$build/guard"
profile=core  # or project or cloudflare
"$build/guard" activation "$PWD" "$INSTALLED_SKILLS_ROOT" "$profile"
```

For a split installation, append `"$SECOND_ROOT"` after `"$profile"`. Both
roots must exist. A selected package must occur in exactly one trusted root.
The optional second root applies to activation only. The discovery example
below checks a single configured root.

The verifier checks source integrity for all profiles and compares complete packages
for the selected installation, including metadata and references. It rejects
missing/extra/changed files; it does not install packages or prove session reload.
Walks are bounded to 256 entries, 16 path levels, and 16 MiB per package; nested
symlinks are rejected. A fresh consumer check establishes discovery. Activation
and behavioral qualification remain separate from source admission.

For explicitly authorized repository-scoped discovery, expose the library under
`.agents/skills` using the host's supported skill discovery mechanism. Preserve
existing links and independently installed skills. An existing session may need
reload; do not claim that source edits changed its instructions.

## Local discovery after a skill release

The optional GitHub and Codex monitor observes each new commit on its configured
branch. It checks changes to the selected profile against merged GitHub objects
and a fresh listing for the configured working directory, Codex home, and scope.
The GitHub status context and private checkpoint share the target identity, so
two targets can report independently on the same commit. A new skill omitted
from every activation profile fails the check.

The [systemd templates](../tools/skill-discovery/systemd/) and example configuration
are not installed or enabled by a source change. Activation requires explicit
authority and a reviewed deployment; see the [runbook](../tools/skill-discovery/OPERATIONS.md).
The timer polls every five minutes while the host is running. It checkpoints the
last verified status and catches up in first-parent order after outages, with at
most two new commits and one failed retry per run. Failures remain on GitHub and
are retried after installation is fixed. A full pending queue, changed history,
rate limit, unavailable GitHub, or unavailable host is reported or held; no status
can be published during an outage. Monitor freshness and logs separately.

From the combined Cargo workspace root, use the temporary build directory above.
For a manual read-only check, substitute the exact 40-character merge commit,
the working directory where the skill should appear, and the installed root:

```sh
CARGO_TARGET_DIR="$build/cargo" cargo run --locked -j2 -p harness-skill-discovery -- \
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
