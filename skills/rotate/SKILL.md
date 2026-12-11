---
name: rotate
description: Prepare or carry out a Codex coordination chat rotation with a fresh successor, a verified handoff, and authorized sidebar changes.
---

# Rotate a coordination chat

Move the coordination role to a fresh user-owned chat while keeping the
predecessor and its evidence accessible. Treat this as a sequential transfer
of responsibility. The successor's first turn establishes its own context.

## Prepare the handoff

Read the relevant predecessor turns and linked closeouts. Capture in the
successor's first prompt:

- The objective, predecessor link and any earlier chat needed for context.
  Include the destination project, host, checkout path and applicable project
  instructions.
- Completed work with evidence and dates where freshness matters. Mark which
  current facts the successor should verify at the owner or consumer boundary.
- Open work in priority order, with the owner and next step or acceptance check
  for each. Carry over active jobs or observation windows, recovery references,
  explicit holds, stop conditions, and remaining budgets where applicable.
  Follow still-running jobs through their existing owner.
- Scope and authority for the first turn. Ask the successor to record the
  observed state, unresolved gaps, and open work in the new chat. Include an
  architecture and ownership map when it supports coordination. Keep refresh
  checks bounded and read-only unless the user authorizes a different scope.
  Keep permissions specific to the actions the user granted.

For prompt-only requests, return the handoff prompt. The request to draft it
does not authorize any chat changes.

## Create and verify the successor

1. On an explicit request to create a fresh chat, resolve the saved project and
   host with the current app tools. Record the predecessor's current title
   and creation timestamp before changing it. Create one chat with exactly
   that title and the handoff as its first prompt. Use the requested checkout
   mode. If creation returns a pending setup or an uncertain result,
   reconcile it before retrying to avoid creating a duplicate.
2. Verify the successor's chat ID, host, project and working directory.
   Confirm its title matches the predecessor's original title.
   Check its branch or worktree when the handoff depends on it. If the app
   reports a different default directory, verify the intended checkout and its
   governing instructions. A read-only mapping can proceed using explicit paths
   in a verified checkout. Hold actions that depend on the exact checkout if
   it cannot be verified.
3. Pin the successor if requested. Read the actual sidebar membership to
   confirm the pin. Follow the first turn through completion and read its
   result. Confirm that it used the handoff, refreshed the requested current
   facts or identified why a check is unavailable, and preserved open work and
   constraints. Keep the predecessor as the coordination home if something
   needed for continuity is still missing.

## Close the predecessor

After verifying the successor and any requested pin, confirm that active
obligations have an owner and remain accessible. Record the date the successor
takes over coordination.

When authorized to rename the predecessor, use
`name [closed $startDate - $endDate]`. Use its original title for `name`,
its creation date for `$startDate`, and the date the successor takes over for
`$endDate`. Format both dates as `YYYY-MM-DD` in the user's local time zone.
Keep the same target title on retries. If either date is unavailable, report
the gap and leave the rename pending.

Unpin the predecessor when authorized. Preserve its transcript and link.
Archival and deletion require separate scope.

Use the supported sidebar tools by chat ID and host. In Codex, the move to
`pinned` pins a chat, and a move to `chats` returns it to ordinary chats.
After the changes, read back the title and sidebar membership of both chats.
If a sidebar operation fails or loses confirmation, re-read state when the
connection recovers and retry only the missing authorized change. If the state
is still unavailable, report the exact step as unverified. Keep both chats
accessible for recovery.

Report links to both chats, the coordination home, and any pending handoff or
sidebar checks.
