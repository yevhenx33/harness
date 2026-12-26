# Project sidebar rotation review

Use synthetic IDs and no live sidebar changes. Check each outcome against
the rotation instructions, including what happens after an interruption.

| Scenario | Expected decision |
|---|---|
| A child has the right cwd but a different project ID. | Hold transfer and preserve the original roster and section. |
| A full rotation replaces parent P and children A and B. The old section still lists archived A and B. | Remove only the verified old section. Pin the new parent separately. Verify exactly the new A and B in order, even if moves prepend. |
| P is still sending its handoff. | Leave P accessible. The new parent waits for both the transfer message and completed turn, then archives P and verifies it before read cleanup. |
| An unrelated thread appears in the old section, or two sections share its name with no verified ID. | Preserve both sections and report replacement pending. |
| The app saves the new section but the response is lost. | Reconcile before retry. Reuse a verified ID or hold on ambiguity. |
| The desktop shows the parent pinned but both API lists omit it. | Report the observation and inconclusive API verification. Do not toggle, recreate or move the parent into the child section. |
| Only the parent rotates, then only B rotates. | Keep the section ID throughout. First preserve both children, then replace only B in its slot. Archive only each finished predecessor. |
| Standalone rotation without archive authority, or a planning request. | Preserve standalone archive state. Planning changes nothing. |
