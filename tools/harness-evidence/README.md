# Local Harness evidence

Build the tool with Rust 1.75+ on Linux. Supply exact local files. The tool
writes JSON to stdout and diagnostics to stderr. Its commands compare or report
evidence and do not change a gate, install skills, or retire transcripts.

~~~sh
cargo run --locked --manifest-path tools/harness-evidence/Cargo.toml -- check-run PLAN.json OBSERVED.json
cargo run --locked --manifest-path tools/harness-evidence/Cargo.toml -- archive MANIFEST.json
~~~

## Test evidence

Keep the schema-1 plan tied to the reviewed requirement and owning recipe.
Each guarantee names its owner, revision-relative file or symbol, observable
outcome, and required case IDs. The plan is an object with a schema number,
an expected execution identity of the same shape as the observation below,
and a guarantees array with entries like this.

~~~json
{
  "id": "writer-ownership",
  "owner": "Publication component",
  "source": "src/publication.rs::commit",
  "outcome": "The current writer commits and superseded writes leave durable state intact.",
  "cases": ["replacement_commits", "stale_write_refused"]
}
~~~

Several guarantees may share a case. Bind the run to the exact source or
artifact, package, target, configuration, executable SHA-256, and run attempt.

An observed schema-1 record has this shape. Populate every execution field from
the runner or its verified records. The plan and the observed record have
independent producers.

~~~json
{
  "schema": 1,
  "execution": {
    "candidate": "source-and-bundle",
    "package": "service",
    "target": "bin:service",
    "configuration": "release-linux-fixture-a",
    "executable_sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
    "run": "run-123:attempt-1"
  },
  "outcome": "passed",
  "cases": [
    {"id": "replacement_commits", "outcome": "passed"},
    {"id": "stale_write_refused", "outcome": "passed"}
  ]
}
~~~

Case and run outcomes are passed, failed, skipped, or incomplete. A JSON
report is returned with exit 0 even when the verdict is failed or unverified.
Use the JSON verdict for a decision. Execution mismatches are listed at run
level. A matching execution distinguishes missing, skipped, incomplete, and
failed cases. Invalid or contradictory input exits 2.
The verifier assumes the identity and per-case evidence came from an admitted
producer. It neither authenticates that producer nor substitutes for the
behavioral assertion. Validate producer and artifact provenance at any trust
boundary.

The command consumes JSON observations from any runner that can supply this
contract. Treat the package as the owning release unit and the target as the
runner's selected executable or suite. Compare each independently executed
target against its own plan. The repository's test recipe owns the expected
cases and identity. A runner or its adapter owns the measured result and
execution identity, including the digest of the executable that actually ran.
Adapter-specific formats live with their producers.

## Archive manifest

Supply a frozen manifest from the archive owner. Each chat lists its required
fragments. A fragment path is absolute or relative to the manifest. A selected
tar member name is relative to the archive and exact. The tool reads JSONL,
JSONL.ZST, ordinary tar, and Tar.ZST, with lowercase suffixes. Selected tar
members can contain plain or Zstandard JSONL. The supported tar paths are
standard and GNU long names. PAX extensions and GNU sparse entries stop
coverage of that container. Links are never extracted or followed. Supported
transcript fragments begin with matching session metadata and contain
newline-terminated JSON records.

~~~json
{
  "schema": 1,
  "limits": {"seconds": 30, "stored_bytes": 134217728, "decoded_bytes": 268435456},
  "skills": ["clean", "scrutiny"],
  "chats": [
    {
      "id": "archived-parent",
      "fragments": [
        {"path": "part-1.jsonl", "native_events": true},
        {"path": "backup.tar.zst", "member": "transcripts/part-2.jsonl.zst", "native_events": true}
      ]
    }
  ],
  "references": {
    "complete": false,
    "roots": ["active-fork", "required-backup"],
    "edges": [["active-fork", "archived-parent"], ["required-backup", "active-fork"]]
  }
}
~~~

The owner declares whether each fragment supports native event observation.
Native load recognition requires matching typed selection and source metadata
on a supported user-message envelope. Explicit skill markers in user text and
skill paths in tool-call arguments are reported as requests and path
references, including paths in structured argument values. Skill catalog
metadata does not establish a load. Use an independent behavioral check
for whether a skill helped. Deduplication uses chat-local message or call
identity with the event kind and selected skill. Unidentified observations
and observations without known turn IDs have their own counters. An unresolved
copied turn is excluded from known turns. A conflicting native selection is
excluded from identified loads. A recognized observation before a truncated
record remains visible with partial coverage. Fragment issues explain malformed
records and coverage lost during a read.

Declared root-to-dependency links can cross active forks and backup
generations. Only the supplied metadata is traversed. Reachable items are
protected by reference; unreferenced items remain unknown when the reference
inventory is incomplete. A complete manifest means complete for that
snapshot. A finding of no declared reference is input to a separate cleanup
review, which owns recovery evidence, current-state rechecks, and authority.

Physical allocation is read from the named file's inode and charged once for
duplicate paths. A tar source's allocation includes the whole container.
Decoded transcript and tool-output bytes describe composition. Reading part of
a compressed archive or obtaining a compact report does not establish how many
physical bytes could be reclaimed.

The scan bounds stored and decoded work, including traversal of unselected tar
members and decompression of selected nested members. It uses cooperative time
checks on reads; use an external deadline if storage can block. The supplied
time, stored-byte, and decoded-byte limits must be positive. Manifest input,
record size, decoder window, event counters, chat population, and printed
reference paths are also bounded. A scan stopped by an input limit reports
partial or unreadable coverage and a reason. Use only the output for the
declared scope. No chat bodies or tool outputs are printed.

## Sync diagnostics and support boundaries

For a fresh read-only comparison, run the direct check from the Harness checkout.

~~~sh
python3 -B scripts/run_sync_assessment.py --root "$CHECKOUT" --remote origin --branch main
~~~

Select the exact checkout, remote and checked-out branch. A conclusive result
can still mean dirty, ahead or diverged. Inspect `host_state`. No diagnostic
authorizes a change, proves deployment, or replaces an independent release
check. The evidence commands above do not read either socket.

### Supported socket behavior

Harness maintains both experimental Linux adapters for local diagnostics. Use a private socket path per
process. Python sends one newline-delimited JSON response and closes. Rust
sends an initial response and accepts subsequent newline-terminated requests.
Reconnect after EOF. Rust serves one connection at a time, with 4 KiB per
request including newline, a one-second line deadline and write timeout,
and up to 256 replies or ten seconds of request reading per connection.
The standalone Rust server needs Python 3, GNU timeout and jq on PATH.
Use the trusted assessment script. Rust checks the result envelope and target,
caps each child output at 64 KiB and shares one timeout across assessment and
JSON validation. This does not sandbox a custom script.

Both servers accept intervals of 0.1–86400 seconds and timeouts of 1–3600
whole seconds (defaults 5 and 120). Python marks a timeout and discards late
results, draining the single worker before retrying. Its Git calls retain their
own timeouts, so shutdown or recovery may take longer than the refresh timeout.

Each line has `service_state`, `sequence`, `verified_at_unix_ms`, `age_ms`,
`refreshing`, `result` and `error`. The [assessment contract](../../contracts/sync-assessment.json)
and [receipt schema](../../schemas/sync-receipt.schema.json) describe the
classification and its nested `result.receipt`. Both adapters accept the
contract's states except `inconclusive` for a successful refresh. Python
loads the contract on startup. Rust embeds it at compile time. After a
state change in the contract, rebuild the Rust adapter and restart both
adapters with the matching assessment script. A receipt's `sync_state`
describes the checkout when observed. It does not indicate freshness.

Only `ready` represents a fresh observation. Before first success, expect
`verifying` or `error` with no result or age. A failed refresh or monotonic
age reaching interval plus timeout makes a previous observation `stale`.
Its result, sequence and wall-clock verification timestamp remain historical.
Only a new success clears the error and advances the sequence. Restart resets
the in-memory history. Consumers must check state before using the result.

For example, a remote outage after a successful check can leave
`result.host_state` equal to `up-to-date` while `service_state` is `stale`.
Treat EOF before a complete frame, invalid JSON and unavailable sockets as
missing observations. Never carry a ready state across a reconnect without
reading a new frame.

Run the [socket client test](../../tests/test_sync_assessment.py) from the
repository root with the dependencies above, Git and Rust 1.75+.

~~~sh
python3 -B tests/test_sync_assessment.py SyncAssessmentTest.test_status_socket_clients
~~~

### Retention decision

Retain both protocols. The [December 16 release](https://github.com/yevhenx33/harness/releases/tag/harness-2026.12.16)
advertised both. Review of that release found verification and documentation
references, but no deployed client in the repository. No matching listener
or dedicated sync unit was identified on the reviewed host. Public code and
issue searches for the script names, default socket names and assessment ID
identified no confirmed caller. The code index missed known repository
references. Custom socket paths, private clients and intermittent jobs remain
unaccounted for.

Before retiring either adapter, the release owner should record the following
evidence for that protocol in the release review.

1. Inventory service definitions, scheduled jobs and client owners across
   supported installations, including custom paths. Resolve unknown usage
   through owner confirmation or explicitly accept the remaining risk.
2. Migrate each caller and verify framing, target selection, unavailable and
   stale results, recovery and reconnect behavior. A direct check alone
   cannot replace a persistent Rust connection.
3. Identify the last compatible release and verify how to restore the
   adapter and reconnect clients. Obtain explicit removal approval and
   communicate the migration before removal. Preserve the direct read-only
   check independently.
