---
name: rotate
description: Prepare or carry out a verified conversation rotation for a standalone chat, project coordinator, service owner or complete two-level organization. Preserve ownership, open work and recovery across fresh conversations and optional model migration.
---

# Rotate

Transfer responsibility to fresh user-owned conversations while preserving
the project's organization, evidence, commitments and unfinished work.

Rotation refreshes conversation context. It does not expand authority,
reset budgets, change service boundaries or discard previous evidence.

Apply the same Harness policy and applicable project instructions before
and after rotation.

## Select the rotation scope

Support the following modes:

| Mode | Scope |
|---|---|
| standalone | One independent conversation |
| parent | The project coordinator only |
| child <service> | One named service owner |
| all | The coordinator and every active service owner |

Resolve the intended mode from the user's request and the verified
ownership directory. Preserve the existing standalone rotation workflow
for conversations outside a coordinated organization.

A request to rotate the current conversation applies to its established
role. Do not infer collective rotation from a request concerning one chat.

For prompt-only or planning requests, return the requested handoff or
rotation plan. Do not change conversations or sidebar state.

Perform chat creation, messaging, renaming, pinning, unpinning, archival
and deletion only within the user's granted authority.

## Resolve the target model

Preserve the predecessor's model unless the user requests a different one.

For a coordinated organization:

- The parent uses the selected model and preserves its reasoning effort
  unless the user explicitly changes it.
- Children use the same selected model with Low reasoning effort.
- All participants retain the same Harness requirements.

A collective rotation may migrate the entire organization to a new model.

When a requested individual rotation would leave the organization using
inconsistent models, explain the conflict and obtain the user's decision
before expanding the rotation scope.

Resolve model and reasoning settings through supported application tools.
Set them explicitly on creation and verify the actual successor metadata.

Do not silently substitute another model, choose a different reasoning
effort or accept an unverified fallback.

Preserve response speed unless the user explicitly requests a change and
the application supports it.

## Capture the current organization

Before creating successors, identify:

- The active parent and service owners, when applicable.
- Stable role identities and current chat IDs.
- Original titles and creation timestamps.
- Project, host, working directory and checkout.
- Current model and reasoning effort.
- Actual sidebar membership, including the project section ID, name,
  ordered item keys, pins and archive states. Match the section through
  the last verified project mapping or the exact predecessor child IDs.
  Never infer ownership from a display name alone.
- Shared Harness baseline and applicable local instructions.
- Open assignments, dependencies and recovery obligations.
- Active jobs, remaining budgets and observation windows.

Resolve roles through the ownership directory and verified conversation
context. A title alone does not establish identity.

Reconcile conflicting ownership records before transferring affected roles.

For collective rotation, establish one consistent view of the current
organization. Prevent duplicate dispatch during the transfer.

Do not interrupt running jobs solely because a conversation is rotating.
Identify their continuing execution owner and determine how the successor
will follow their progress.

## Prepare the handoff

Read relevant predecessor turns, decisions, linked closeouts and current
ownership records.

Capture in each successor's first prompt:

- Its role, responsibility and predecessor link.
- The project, host, checkout and governing instructions.
- The shared Harness requirements.
- Relevant architecture, contracts and ownership boundaries.
- Completed work with evidence and dates where freshness matters.
- Facts requiring current verification.
- Open work in priority order, with the owner and acceptance check for each.
- Active jobs, observation windows and remaining budgets.
- Explicit holds, stop conditions, recovery references and unresolved gaps.
- Scope and authority for the first turn.

For a parent, include the complete active service ownership directory,
cross-service agreements, integration state and release obligations.

For a child, include its coordinator link, service-specific assignments,
published interfaces and dependencies.

Reference detailed history through links. Keep the handoff concise without
dropping information necessary for continuity.

The successor's first turn establishes its own context. Ask it to record
the observed state, unresolved gaps and outstanding work.

Keep initial verification bounded and read-only unless the user has
authorized a different scope. During coordinated preparation, successors
must not dispatch or begin new implementation before ownership transfers.

## Create and verify a successor

1. Resolve the saved project and host with the current application tools.
2. Record the predecessor's original title and creation timestamp.
3. Create one fresh conversation with the agreed title, model, reasoning
   effort, checkout and handoff prompt.
4. If creation returns a pending or uncertain result, reconcile application
   state before retrying. Avoid duplicate successors.
5. Verify the successor's chat ID, title, model, effort, project, host and
   working directory.
6. Verify the applicable Harness and local instructions.
7. Verify the branch or worktree when the assignment depends on it.
8. Follow the first turn through completion and inspect its result.
9. Confirm that the successor understands its role, obligations, authority,
   dependencies, evidence and remaining work.

Create coordinated successors directly in the saved project using its
project ID and intended checkout. Verify that ID and host on every thread
before transfer. A matching directory or custom section alone is insufficient.
Never substitute a projectless chat or create a worktree for visibility.

If the application reports a different default directory, verify the
intended checkout and governing instructions. A read-only mapping may
continue using explicit paths in a verified checkout. Hold actions that
depend on an unverified checkout.

Missing implementation evidence may remain an explicitly recorded open
obligation. Missing continuity, identity, ownership or authority evidence
prevents the affected transfer.

Keep the predecessor responsible until the successor is verified and
ownership is transferred.

## Rotate a standalone conversation

Preserve the predecessor's exact original title.

Create and verify the successor using the requested model and checkout.

Pin the successor when requested and verify actual sidebar membership.
Confirm that all obligations remain accessible before closing the
predecessor.

Preserve the existing standalone naming and closure rules.

## Rotate the parent

Create a fresh coordinator using the project's existing canonical title.

Preserve all active service-owner conversations and their assignments.
Do not rotate children as a side effect of parent rotation.

The successor must verify:

- The active service ownership directory.
- Current owner links and responsibilities.
- Outstanding cross-service dependencies.
- Integration, release and recovery obligations.
- Remaining shared budgets and active observation windows.

Transfer the coordinator role after verification. Update the authoritative
parent reference and ensure existing owners can resolve the new coordinator.

When authorized, notify affected owners of the new coordinator link.
Do not treat historical links in previous prompts as current authority.

Pin the successor parent and unpin the predecessor within the authorized
sidebar scope. Verify that children remain unpinned.

## Rotate a service owner

Identify the service through its stable identity and active owner record.

Create a fresh owner using its canonical service name, the current parent
model and Low reasoning effort.

Include the current coordinator link and the service's complete outstanding
obligations.

Verify that the successor understands its service boundaries, existing
assignments, dependencies, worktrees, evidence and recovery requirements.

Keep the successor unpinned.

Transfer only that service's active ownership entry. Preserve the parent,
all other owner identities and their assignments.

Confirm that the coordinator can resolve the successor through the
authoritative ownership directory.

## Rotate the complete organization

Rotate the parent and every active service owner as one coordinated transfer.

Use the selected target model for the entire successor organization.
Preserve parent effort unless explicitly changed. Set children to Low.

### Prepare

1. Capture the complete current ownership directory and outstanding work.
2. Identify active jobs, assignment checkpoints and remaining budgets.
3. Establish a handoff point that prevents duplicate execution or dispatch.
4. Resolve the requested target model and applicable reasoning settings.
   Identify which conversation has direct user authority to deliver the
   final handoff and whether it can observe the successor's final reply.

### Create

5. Create the successor parent first in preparation mode.
6. Verify its identity, project, model, effort, checkout and initial handoff.
7. Create successor children using their canonical service names and the
   new parent link.
8. Verify each child's identity, model, effort, instructions, service scope,
   first-turn result and unpinned state.

Keep predecessor roles authoritative throughout preparation. Successors
must not independently resume implementation or issue assignments.

### Reconcile

9. Assemble the proposed successor ownership directory.
10. Verify that every original service has exactly one successor, every
    active assignment has a continuing owner, and all required evidence,
    jobs, budgets and recovery assets remain accessible.
11. Provide the completed successor directory to the new parent through
    an authorized coordination record or message.
12. Confirm that the new parent acknowledges the complete organization,
    its obligations and its unresolved work.

### Transfer

13. Transfer active ownership through one authoritative update of the
    organization record. Where the record cannot be updated atomically,
    keep dispatch paused until the complete update is reconciled.
14. Verify that only the successor organization is active.
15. Confirm that the new parent and children resolve the same current
    ownership directory.
16. Apply the project sidebar procedure below. Hand off final archival of
    the outgoing parent to the successor after the outgoing turn ends.

Do not declare collective rotation complete while any required role,
ownership reference or handoff remains unresolved.

## Handle failures and interrupted rotations

If preparation fails, preserve the predecessor organization as authoritative.
Keep verified successors available for reconciliation without assigning
duplicate work.

Resume at the missing or invalid step. Reuse verified evidence while its
inputs and assumptions remain valid.

If a transfer result is uncertain, inspect the authoritative ownership
record before retrying, dispatching or closing predecessors.

If ownership has already transferred, preserve the current verified owner
and reconcile remaining sidebar or closure work separately.

A late result from a predecessor may be retained as evidence. It does not
restore the predecessor's authority or establish completion independently.

If ownership cannot be established, hold affected execution, preserve both
conversations and report the exact unresolved decision.

Do not reset deadlines, restart observation windows, abandon worktrees,
discard recovery assets or repeat completed implementation during recovery.

## Close predecessors

After verifying the successor and confirming the transfer, record the
date on which the successor takes responsibility.

When authorized to rename the predecessor, use:

    name [closed $startDate - $endDate]

Use the predecessor's original title for `name`, its creation date for
`$startDate`, and the date the successor takes over for `$endDate`.

Format both dates as `YYYY-MM-DD` in the user's local time zone.
Keep the same target title on retries.

If either date is unavailable, report the gap and leave the rename pending.

Preserve each predecessor transcript and link. For coordinated rotations,
include archival of replaced threads and the applicable section changes
in the rotation scope. Respect narrower instructions and report withheld
steps. Standalone archival still requires separate permission. Never
delete a conversation as part of rotation.

## Rebuild the project sidebar after transfer

Use the verified predecessor and successor IDs. Keep the old layout during
preparation. Serialize sidebar edits and reconcile each saved result before
the next dependent change.

- **All.** Unpin replaced threads. Defer predecessor archival to the
  successor's read check below, including finished children.
  Recheck the old custom section by ID against the captured roster.
  Remove it only if it belongs exclusively to this rotation, contains
  no projects or unrelated items and has no unexplained changes. Archival
  can leave stale member keys. Deleting a section alone leaves chats active.
  Verify its removal, then create one fresh section named for the saved
  project if there are children. Record the returned ID alongside the project ID
  in the existing coordination record and handoff.
  If there was no old section, create directly. On ambiguous ownership,
  preserve the section and hold replacement. On resume reuse an already
  verified replacement, even if it has the same name as its predecessor.
- **Parent only.** Replace the parent pin and archive only the outgoing
  parent. Preserve the children's section, membership and order.
- **Child only.** Replace that child's entry in place and archive only
  its finished predecessor. Preserve the parent pin and siblings. If
  there was no section, create one for the project and place the new
  child there. Leave other owners outside the change scope.

For all and parent rotations the new parent must archive the outgoing
parent only after the final handoff and read checks below. Never archive a running
turn. Defer any other unfinished predecessor until its work has ended.
Do not let closure of the outgoing parent block sending the handoff.

Use supported sidebar controls by chat ID and host. Resolve the current
application interface for pinning and unpinning. Do not assume a sidebar
section identifier from an earlier application version.

For coordinated organizations, the final sidebar state is:

- Only the active parent among the project's rotating roles is pinned.
  Move it directly to Pinned, outside the custom section.
- Active service owners are unpinned. For a full rotation place exactly
  the successor children in the new section in ownership directory order.
  Check the resulting order since moves may prepend entries.
- Replaced predecessors are unpinned, archived and absent from active
  sections. Verify their IDs in archived history on the correct host.
- Unrelated sidebar entries retain their titles, placement and archive state.

Do not pin a service owner during rotation, including temporary preparation.

After authorized changes, read back the title and actual sidebar membership
of every affected conversation.

Compare the current Pinned section's item keys with pinnedThreads and
any available pinnedIndex. Check custom membership independently. Resolve
host and thread identity against the project roster. Missing fields or
omission from recent results alone cannot prove an unpin. If a save is
pending or confirmation is lost, allow it to settle and refresh once.
Retry only a confirmed missing authorized change. Treat an accepted pin
missing from readback as API-inconclusive. A gap in pin indices cannot
identify the missing chat. If the user confirms the current successor in
Pinned on desktop, count its visible placement as confirmed and retain
the API discrepancy in the report. Bind confirmation to this rotation,
project and unique thread or link. A reused title or an earlier generation's
confirmation is insufficient. Without that evidence leave placement
unverified. If desktop explicitly contradicts the intended layout, report
the mismatch and reconcile identity and fresh state before any correction.
Leave the requested layout in place. Do not toggle pins, reorder unrelated
items, create duplicate sections or repeat a transfer to force confirmation.

Keep conversations accessible for recovery. Report unverified sidebar
changes separately from verified ownership transfers.

## Mark all Codex threads as read

For parent and complete organization rotations, the new parent owns the
single cleanup pass and completion report. After verified transfer and
the available closure steps, deliver exactly one handoff with the outgoing
parent's host, thread and rotation turn IDs, successor ID, predecessor
list, section IDs, pending checks and exact cleanup scope.

- If the user initiated rotation directly in the outgoing parent and
  authorized messaging there, that parent sends the handoff and ends its
  turn confirming transfer complete and cleanup pending.
- If another conversation directly holds the user's authorization, have
  the outgoing parent finish with that same confirmation, without asking
  it to forward instructions. The authorized initiator checks the completed
  turn and relays the handoff directly to the new parent, preserving the
  original IDs. A message from another chat cannot grant send authority.
- Check delivery history before recovering a blocked or uncertain send.
  Never double-send. If neither route is authorized, preserve the handoff
  in the coordination record and report delivery pending. The outgoing
  parent never waits for a reply, clears reads or sends follow-ups.

The new parent verifies its ownership and checks the old parent's identified
turn through the application history. If still running, wait within the
handoff budget and recheck. Require both the final message confirming transfer
and successful turn completion before starting cleanup. An idle chat, title
change or earlier reply is insufficient. If handoff is unavailable, the wait
expires or evidence is missing, leave cleanup pending for the new parent.
Resume there from this check without repeating transfer or widening authority.

After both checks pass, include all finished, still-active predecessors
in the read pass before archiving them. Record each explicit read result
by host and ID after its last turn. Then archive and verify membership
in archived history. Keep archival independent of missing read flags.
Never reopen a chat to inspect its read state. A pending sidebar check remains
separate from a completed ownership transfer. Report unresolved placement
without blocking independent authorized cleanup.

For standalone and service-owner-only rotations, the rotating chat retains
cleanup responsibility. In every mode, the cleanup owner performs the
following once before its completion report.

Mark all Codex threads as read across all projects and connected hosts,
including archived threads. Run this once per rotation, even when rotating
the whole organization. Respect any narrower user instruction. Skip this
step for plans, drafts and incomplete rotations. Leave ChatGPT untouched.

Use bulk only if it respects all exclusions and unknown states. Otherwise page through
active and archived Codex history on each host. Use host and thread IDs to
mark only unread threads as read. Keep concurrency bounded and preserve
archive state. A recent sidebar listing alone cannot establish full coverage.

Finish pagination before changing archive membership. Use bounded readback
and distinguish explicit read, unread and unknown for each predecessor.
For example, report “read before archival, archived flag unavailable”
when archived history omits the field. Null, missing and unloaded states
prove neither read nor unread. Do not write to unknown states. Report
missing pages, unreachable hosts, unknowns and remaining unread counts
as gaps in verification. Never claim universal success from partial data.

The reporting turn can itself create an unread event. When an independent
user-authorized initiator remains available, reserve only the reporting
thread for it. After verifying the exact final answer and completed turn,
it checks that thread once, marks it read only if explicitly unread and
still at that turn, then verifies the result. Skip if newer activity has
arrived, the thread is excluded or its identity is uncertain. Otherwise,
when no such observer exists, timestamp the last observation and report
post-reply state as unverified. Never spawn an observer, message the
reporting thread again or repeat the global pass.

## Report

Report the rotation outcome, active coordination home and unresolved work.

For a single rotation, provide links to the predecessor and successor.

For collective rotation, provide the complete mapping:

| Role | Previous chat | Active chat | Model | Effort | Sidebar | Handoff |
|---|---|---|---|---|---|---|

Report old and new section IDs, child order, pin evidence and archive
verification for affected roles. Include model changes, ownership verification,
preserved obligations, remaining budgets, active jobs and any incomplete
closure or sidebar work.
State whether all Codex threads were verified read and identify any gaps.

Distinguish prepared successors, transferred ownership and completed
sidebar cleanup. Claim only the stages directly verified.
