# Project sidebar rotation review

Use synthetic IDs and no live sidebar changes. Check each outcome against
the rotation instructions, including what happens after an interruption.

| Scenario | Expected decision |
|---|---|
| A child has the right cwd but a different project ID. | Hold transfer and preserve the original roster and section. |
| A full rotation replaces parent P and children A and B. The old section still lists archived A and B. | Remove only the verified old section. Pin the new parent separately. Verify exactly the new A and B in order, even if moves prepend. |
| P is still sending its handoff. | Leave P accessible. The new parent waits for both the transfer message and completed turn, then checks P’s read state before archival and verifies archived membership. |
| An unrelated thread appears in the old section, or two sections share its name with no verified ID. | Preserve both sections and report replacement pending. |
| The app saves the new section but the response is lost. | Reconcile before retry. Reuse a verified ID or hold on ambiguity. |
| The desktop shows the parent pinned but both API lists omit it. | Accept current, uniquely identified desktop placement and report inconclusive API verification. Do not toggle, recreate or move the parent into the child section. |
| Only the parent rotates, then only B rotates. | Keep the section ID throughout. First preserve both children, then replace only B in its slot. Archive only each finished predecessor. |
| Standalone rotation without archive authority, or a planning request. | Preserve standalone archive state. Planning changes nothing. |
| A pin request succeeds. The only confirmation names a previous generation with the same title. | Leave placement unverified. Do not retry on omission or infer identity from an index gap. |
| A user runs the test from a separate authorized conversation. P cannot forward messages. | The initiator relays once after P finishes. The successor checks P's original turn and transfer confirmation independently. |
| The send timed out and neither delivery nor permission to relay can be established. | Preserve the handoff and pending status. No second send or cleanup. |
| A finished predecessor is unread before archival. Archived history omits its flag. | Mark and verify while active, archive after pagination, then report pre-archive evidence and the unknown archived flag separately. |
| A separate authorized initiator sees the exact successor report complete and unread. | Clear only that reserved thread once and verify. Skip on intervening activity or unknown state. |
| The reporting chat has no independent observer. | Report the observation cutoff and unverified post-reply state. No additional chat or global pass. |
