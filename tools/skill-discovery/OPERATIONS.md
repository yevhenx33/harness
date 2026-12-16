# Local skill discovery monitor

These instructions describe a proposed deployment. Committing this repository or
merging a PR does not install or start the monitor. Publication and activation
each require explicit authority. The monitor reports a post-merge GitHub commit
status; it cannot block a merge or report while this host or GitHub is offline.

## What it owns

The optional Linux user-level timer runs one bounded process per target. It follows
the configured GitHub branch from a pinned baseline and examines commits in
first-parent order. It compares new, changed or newly selected packages with
merged GitHub objects and requests a fresh Codex listing for the configured
cwd and Codex home. Each package must be enabled at the expected path and
scope. Packages leaving the selection must be absent. A new skill missing
from every profile fails. A no-change success provides no discovery evidence.

Explicit-only skills such as `scrutiny` can appear enabled in `skills/list`
while `allow_implicit_invocation: false` requires explicit invocation. The
monitor never installs or invokes skills. It cannot prove automatic selection
or refresh an already-open desktop selector.

The monitor derives the `harness/local-skill-discovery/<digest>` status context from
the v2 identity format, machine ID, effective user, target name, repository,
branch, actor, profile, canonical directories, root scopes and baseline. The checkpoint
uses the same context and rejects state from another target before contacting
GitHub. It verifies that the authenticated actor matches the configured actor before any
status write. An existing status under that context from another actor stops
processing. The configured `gh` account needs repository read access and commit
status write permission. Prefer a dedicated least-privilege credential where
available; the existing account can have broader privileges. Do not place a
token in the example configuration or journal.

Each run handles at most two new commits and retries at most one failed check.
Status writes are read back before the checkpoint advances. An ambiguous write
is read back before a subsequent write. The private checkpoint has at most 128
pending failures. Each remote verification client allows at most 128 GitHub
calls and 48 MiB of responses, with a 60-second deadline checked between
calls. The monitor separately reads branch history, checks the actor and
reconciles statuses. Individual GitHub commands time out after 20 seconds.
Selected package content is limited to 32 MiB in total, 16 MiB per
package and 256 entries per package. The service additionally limits memory to
512 MiB, CPU to one core and its run to 10 minutes. These are limits, not measured
resource use.

The timer runs approximately every five minutes when its previous run has
finished. After an outage it catches up in order, two commits per run. At 128
pending failures, new processing stops to preserve evidence. Reconcile pending
failures as described below. A bad checkpoint,
rewritten branch history, unavailable GitHub, permissions failure, or rate limit
also holds progress. Review the journal and monitor freshness; a missing status
is not a pass. The baseline and checkpoint must not be reset to skip history.

## Prepare and activate after approval

1. Merge the reviewed implementation through a Harness PR. Verify the merged
   commit, repository checks, and the prior binary/configuration if upgrading.
   Build the binary from that exact merged commit with the locked dependencies;
   verify its identity and retain the previous binary for rollback. Install it at
   `~/.local/lib/harness-skill-discovery/harness-skill-discovery`, outside any
   task worktree. Replace an existing binary atomically only after preserving it.
2. Check for existing units, configuration and state before writing. Fill in the
   reviewed [configuration](systemd/config.example.json) for this target. The
   single-target unit expects `~/.config/harness-skill-discovery/config.json`
   with mode `0600` and a user-owned mode `0700` directory at
   `~/.local/state/harness-skill-discovery`. Set `state_dir` to its absolute
   path. Give additional targets distinct config files, private state directories,
   and unit names. Match `ExecStart`, `ReadWritePaths` and per-target runtime
   directories to those paths.
   Select an explicit trusted first-parent baseline on the configured branch.
   An empty state directory starts after that commit and publishes statuses
   for the subsequent commits. Choose the predecessor of the first commit
   that needs a result.
3. Create mode `0600` `~/.config/harness-skill-discovery/environment` with the
   actual `PATH` containing the trusted `codex` and `gh` executables. Confirm
   `GH_HOST=github.com gh api user` is the configured actor without printing
   credentials. Verify the cwd, trusted roots, scopes and Codex home.

   The user systemd service expects a readable regular file at
   `%h/.codex/installation_id`. Verify it without printing its contents. Codex
   opens the ID read-write, so `ExecStartPre` copies it with mode `0600` into
   the private per-run directory `%t/harness-skill-discovery/`. `BindPaths`
   mounts that temporary copy over the original inside the service while the
   rest of the home stays read-only except for the checkpoint directory.
   For another `codex_home`, update both the copy source and bind destination
   to its installation ID. Keep credentials out of the ID and runtime directory.
4. Install the reviewed [service](systemd/harness-skill-discovery.service) and
   [timer](systemd/harness-skill-discovery.timer) under
   `~/.config/systemd/user/`, without overwriting unrelated units. Verify the
   units and their sandbox paths. After explicit activation authority, run
   `systemctl --user daemon-reload` and enable and start only
   `harness-skill-discovery.timer`. The user manager must remain available when
   the user is logged out if scheduled runs are required then.
5. Verify the timer is enabled and active, inspect its first service result and
   journal, and independently read the status on the merged implementation
   commit. This verifies scheduling and status publication, but a no-skill-change
   result does not prove a new-skill check. Run the documented read-only
   `configured-check` below for a known release and verify the fresh listing
   separately. Record the actual monitored host, cwd, merged identity, status and
   remaining limitations in the release review.

## Failure, recovery and retirement

Keep a copy of the prior binary, config, and complete state directory when
upgrading from a v1 monitor. A v1 checkpoint has no target identity, so v2 rejects
it. Use a fresh private state directory with a reviewed baseline and consider
the old pending commits when selecting it. Follow the v2 upgrade steps below when
changing a field that determines the target context.

Use `systemctl --user status harness-skill-discovery.timer` and
`journalctl --user -u harness-skill-discovery.service` to inspect scheduling and
diagnostics. Compare the checkpoint's `last` with the configured branch on
GitHub and read pending commits' statuses under the checkpoint's context.
Resolve authentication, network, profile,
package or app-server failures at their owner. A missing or wrong installation
requires a separately authorized installation; this monitor only detects it.

If a historical pending commit cannot match a later installed release, or the
pending queue is full, preserve the checkpoint and identify each affected
commit and its existing failed status. With authority to operate the monitor,
stop only this timer and wait for its service to finish, preserve a copy of the
checkpoint, and remove only specifically reconciled historical commit IDs from
the `pending` JSON array and their matching `held` or `retries` keys.
Keep `last` unchanged and do not remove unresolved entries
or change their GitHub statuses to success. Validate the JSON and private file
ownership/mode, then restart the timer and verify forward progress. Escalate a
rewritten history or ambiguous ownership rather than skipping commits.

To roll back an upgrade, stop only this timer and allow its service to finish.
Restore the preserved binary, units, configuration, and corresponding checkpoint.
Reload the user manager and restart only the timer. If retiring the monitor,
disable and stop only its timer and service, preserve the checkpoint and release
evidence according to the owner's retention decision, and leave existing GitHub
statuses intact. Neither rollback nor retirement implies deleting installed
skills, production data, unrelated units, or recovery assets.

## Upgrading a v2 target

The host owner should preserve the prior binary, units, configuration and private
checkpoint together while the timer is stopped and the service is idle. Record
the current context, baseline, last processed commit, all pending IDs and their
status histories. These steps require separate host and publication authority.

* Keep the v2 configuration for an unchanged target. The context digest and
  checkpoint version stay at v2. Legacy pending entries start eligible. Optional
  `held` and `retries` maps apply only to IDs in the existing pending array.
* To explicitly trust a second installation directory, set `version` to 3, keep
  the primary `installed` and `scope`, and add the following field using the
  actual canonical directory and observed scope. An empty array keeps the
  single-root identity.

```json
"additional_roots": [{"installed": "/absolute/second/skill-root", "scope": "user"}]
```

A second directory or changed scope creates a **different status context**.
For web-perf in another root, preserve the original target's pending failures,
checkpoint and remote statuses. Use a separate private state directory and
matching unit write permission. Start with empty state and replay from the
original trusted first-parent baseline. Verify it precedes every pending
commit, since the monitor starts after the baseline. Hold activation if the
branch history or pending coverage cannot be confirmed.
Never relabel the old checkpoint or copy a newer cursor into the new context.
Review both histories before switching operational monitoring. Roll back by
restoring the preserved old set and retaining the separate new evidence.

Use `harness-skill-discovery configured-check CONFIG_PATH MERGED_SHA` to exercise
the exact roots, profile, Codex home, cwd and scopes without checkpoint or status
writes. Check a known change in each root. An empty result leaves discovery untested.
The two roots must be distinct. A changed package must exist in exactly one,
with matching installed files, listing path and scope. Even identical duplicates
fail. The GitHub tree supplies each file's immutable Git object ID. The checker
hashes the installed bytes with the Git blob header, then rereads the installation
after discovery. A profile move within the effective selection requires fresh
verification. Leaving that selection requires absence from both roots and the
fresh listing, even if a different profile retains the source. Missing target
profiles require owner review. The checker never removes packages.

## Diagnosing pending checks

The journal identifies spawn, initialization, listing request or listing
validation. A closed response stream and a response timeout are separate errors.
Only a saturated stderr byte count is retained. The app-server receives an
allowlist of runtime variables and no inherited GitHub credential variables.
An early disconnect alone cannot establish its cause.

Transient failures retry after five minutes, doubling to six hours. A changed
branch tip invalidates prior retry decisions so the checker can compare affected
packages with the newer selection. If a newer tree or selection supersedes an
affected change, the monitor checks status ownership and journals
`historical/unverified` with the exact commit, observed tip, context and
reason. It posts nothing for that commit. An absent status stays absent and
existing failures remain intact. After journaling, the monitor advances in
order or retires the pending retry. Neither action establishes success.
Missing or malformed comparison evidence cannot establish supersession.
A matching historical check verifies the installation at check time only.

Missing, duplicate, stale and invalid installations wait for a change in the
failed package's directory or nested metadata in either root. The monitor checks
at most 256 entries per package per root and shares observations across pending
IDs within the poll. Inaccessible or oversized inventories use timed retries.
Metadata changes only trigger verification and cannot establish success.
For an explicit recheck after an operator correction, stop the authorized timer,
wait for idle, preserve the checkpoint and atomically remove only the relevant
ID's scheduling entry from `held` or `retries`. Keep the ID in `pending`,
preserve all other fields and private permissions, then resume and confirm
status readback and checkpoint progress. Never clear a pending ID to force a pass.
