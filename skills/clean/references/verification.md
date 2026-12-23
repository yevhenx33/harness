# Verification before and after cleanup

Use the relevant checks while classifying findings. During read-only work,
use existing proof and report missing evidence. Do not start a build, restore,
write test, live probe with material risk or other separately controlled action
without authority.

## Establish evidence

Age, size, a matching name, stopped status, absent tags, generated content,
ignored files and apparent duplicates are leads. Verify the exact identity,
owner, purpose, lifecycle, consumers, open work, retention and recovery set.
Check aliases, scheduled uses and references from other generations. Use
existing domain skills and owner-supported interfaces. Hold unresolved items.

- **Source and Git.** Trace behavior through dynamic consumers and failure
  paths. Verify the replacement at the consumer. Compare intended content
  with the accepted destination, including squash or rebase merges. Inspect
  dirty, untracked and relevant ignored files, refs, PRs, tasks, process users
  and evidence outside the checkout. Never force-remove a worktree or discard
  dirty, untracked, unrelated or unmerged work.
- **Builds, containers and guests.** Verify reproducibility and rebuild cost,
  active builds, executable users, mapped files and rollback dependencies.
  Check exact image and volume identities, mounts, shared cache users and
  descendants. A safe leaf does not make its parent safe. If an operation
  could also remove unrelated records, hold it. Verify any replacement guest
  chain can be reopened independently before retiring its backing files.
- **Databases.** Use the owner's consistent backup and database-native
  retirement operations. Never delete live database files. Preserve SQLite
  databases with required WAL state. Verify writer and reader cutover,
  checkpoints, restored history and consumer continuity. Distinguish logical
  deletion, asynchronous completion and actual physical reclamation.
- **Evidence and recovery.** Verify canonical assets, manifest coverage,
  retention holds and the restoration proof required by the task. For
  consolidation or compression, verify the retained representation can
  reconstruct required contents, paths, permissions, link semantics and
  independent writable copies. Verify restored data against original
  manifests and applicable reader behavior. A matching digest alone cannot
  prove usability. Remote presence alone cannot prove recoverability.
  Preserve unique failed evidence and required parent archives.
- **Runtime and tasks.** Check active processes, working directories, file
  descriptors, memory mappings, symlinks, mounts and scheduled consumers.
  Confirm the actual listener or task identity and protect shared transports,
  unrelated previews, active conversations and required transcript ancestry.
  Credential remediation, history rewriting and external messages require
  separate authority.

## Bound each batch

1. Bind exact candidates to existing authority, exclusions, budget, recovery
   evidence and expected result. Account for staging, archive, rebuild and
   restoration peaks on each filesystem. Preserve required free-space floors.
2. Immediately refresh identity, ownership, active references and protected
   state. Before retiring a path check enabled timers, cron jobs, services and
   job configurations that can use it later. Resolve references with owners.
   Hold changed or unverifiable candidates and continue unaffected checks.
3. Use the narrowest supported operation. Require applicable explicit authority
   for force flags, pruning or protection overrides. Never bypass unresolved
   safety checks. Retire dependents before unused parents. If the result is
   ambiguous, reconcile state before further mutation. Never replay blindly.
4. Verify exact absence or intended state independently, including unexpected
   collateral changes. Confirm active and rollback identities, consumer
   behavior, historical coverage and recovery as applicable. Preserve evidence
   outside retired paths. Retire authorized temporary reconstruction material
   when no longer needed for verification or recovery.

## Measure and search for what remains

Compare like-for-like snapshots, distinguishing apparent size, allocated bytes,
inodes, estimated recoverable bytes and observed free-space change by filesystem.
Count hard-linked allocations once. Check references outside the candidate set.
Avoid summing shared layers, extents, caches and parent images. Account for new
archives, verification material, deleted open files, pending reclamation,
reservations and concurrent writes. Moving data can free one mount and consume
another. Explain differences or label attribution uncertain. Report measured
CPU, memory, latency or maintenance effects where relevant and available.

After each batch, update changed families and affected consumers. Look for
released parents, abandoned helpers, regenerated outputs, empty trees and old
identities in manifests or launchers. Cross-check a different inventory, such
as live routes against enabled launchers or registered Git state against
independent source bundles. Reclassify and rank remaining opportunities with
their exact blockers. Carry protected state forward even if no user repeats it.
