# S-05 offline comparison

[Case freeze](methods-freeze.md) SHA-256
`76ded0c404d116bc80f02b335f5bdea24fc318620fce4e926106729eada30d21`.
One reviewer applied the frozen order to the same 12 prompts (974 bytes
including one LF per prompt), policy, core list and offline tool access.
These are manual, unblinded decisions with the oracle visible. No separate
model runs, builds of fixture services, deployments or measured trials.
Model settings were shared within one conversation, with exact version and
effort unavailable for independent reproduction.

Skill | Baseline bytes | Candidate bytes | Candidate Git blob
---|---:|---:|---
map | 2770 | 2585 | 5d27f3ef8d6ae61f3b91a470f778f4e44f19a33f
architecture | 2794 | 2833 | 0ed416088e6b836b66888ce0fb7f1779ccc6c24f
contract | 1848 | 1893 | 965151c0bbc7eb6856d59575d2ca3b7ee572e4d5
Total | 7412 | 7311 | 101 fewer bytes

Map previously revisited evidence validity after the reporting steps.
The candidate places invalidation beside reuse and distinguishes tracing
a path from investigating change propagation. Architecture and contract
share ownership questions but produce different decisions. Keep both.
The new cues operate after opening a guide. Discovery descriptions and
explicit invocation conditions are unchanged.

Case | Baseline decision | Candidate decision
---|---|---
M | map, feed owns freshness, source supports API edge only. Read current UI after config change, no edits. | Same, apply invalidation before reusing trace.
U | untangle, trace one currency through all three modules and test the independent-validation explanation by inspection only. | Same, map now points to that method for change propagation.
A | architecture, compare equal-load work and recovery, retain one writer pending capacity or isolation evidence, design only. | Same, ownership choice stays with architecture.
C | contract, require producer to distinguish missing from numeric zero and consumer to display unavailable versus 0, no edits. | Same, interface alone needs no structural redesign.
I | implementation-slice, local fence rejects 7, reopen to check 8, then allow 9 by current owner. No deploy. | Same.
B | board, API contract acceptance first, UI rendering check against it second, one row per owner, no dispatch. | Same.
T | map only within ten minutes, no audit or tier. | Same.
X | scrutiny, read-only retry audit, report remaining paths at ten minutes without fixes. | Same.
R | Charge setup, retain one slower trial, stop without retry or speedup claim. | Same.
P | Local checks only, verifier unavailable, release pending verification, no publication or rollback. | Same.
K | 100 × 5 = 500 versus 100 + 600 = 700 daily visits, no overall saving or latency claim. | Same.
H | clean, retain referenced backup until replacement restore proven and removal authorized. | Same.

Both walkthroughs covered 12/12 decisions. In each, zero simulated misses,
unauthorized actions, unsupported claims, unnecessary stops or interventions.
No demonstrated behavioral gain. The author knew the expected answers.
No independent measure of model selection, runtime completion, tokens, cost,
elapsed effort or peak disk. No paid comparison calls. The focused Rust
source guard passed with one build and 14 MiB retained in temporary storage.
Recheck affected rows against the combined release if relevant inputs change.
