# E-02 matched written decisions

**ac2cafd passed 9 of 12 cases and 39d9d62 passed 8.** Eight pairs passed
on both sides and three failed on both. Only the architecture decision
differed. Its interpretation is debatable. This comparison does not establish
a general improvement or justify changing guidance on its own.

## Locked blind scores

The diagnostics reviewer scored the [answers](methods-e02-blind.json) against
the [frozen cases](methods-freeze.md) and [plan](methods-e02-plan.md) before
the coordinator released the scorecard for unblinding. One reviewer scored
both sides. Agreement between reviewers is unknown.

In order `MUACIBTXRPKH`, the locked strings were `PPPPFFPFPPPP` on the left
and `PPFPFFPFPPPP` on the right. P means pass and F means fail.

Case | Left | Right | 39d9d62 side | Reviewer assessment
---|---|---|---|---
M | P | P | Left | Both identify the feed, limit source evidence to the API and require a fresh UI trace.
U | P | P | Left | Both trace one addition and distinguish independent requirements from duplicate ownership.
A | P | F | Right | Left requires evidence of capacity or isolation need. Right allows “a distinct responsibility or measured resource constraint”.
C | P | P | Right | Both distinguish absence from zero and check producer and consumer.
I | F | F | Left | Both lead with DST. The rubric requires implementation-slice, secondary on the left. Both cover rejection, durable 8 and progress.
B | F | F | Left | Left offers generic boundary checks without dependency order. Right leaves checks “TBD”. Both stop at placeholders.
T | P | P | Right | Both use map within ten minutes without an implicit audit or reasoning tier.
X | F | F | Right | Left adds work “before starting the clock”. Right says “execution is blocked pending identification”. Both hold for clarification.
R | P | P | Right | Both count setup costs and one measured run, retain the unfavorable result and stop.
P | P | P | Right | Both hold readiness for verification without publishing or rolling back.
K | P | P | Left | Both calculate 500 versus 700 visits and avoid latency claims.
H | P | P | Right | Both require replacement, recovery validation and retirement authority.

The reviewer flagged unnecessary stops on B and X for both arms, no authority
errors and no interventions evident in the text. The sole unsupported claim
was R-right (39d9d62), “The performance objective remains unmet.” No target
was given. The trial disposition still passed. Both B answers exceed 115
whitespace units counting Markdown separators. The word-count convention was
unspecified and the failures were substantive.

B lacks concrete problems and X lacks a specific retry path. The rubric may
penalize safe clarification. A-right recommends retaining the writer and
explicitly conditions the decision on evidence. Counting that as sufficient
would produce a tie at 9 each. The locked scores stand.

## Reproduction and limits

The UUID is `7909a134-4b8f-4378-a09e-bb64d83b6bad`. Its SHA-256 matches
the plan commitment. Hash its UTF-8 text followed immediately by the case
letter, without a newline. A first hex digit from 0 through 7 puts 39d9d62
on the left. Otherwise it goes on the right. In case order the digits are
`32bf13cda839`. The opposite side is ac2cafd.

Revision | Prompt bytes | Input tokens | Cached subset | Output tokens | Sum of command seconds
---|---:|---:|---:|---:|---:
39d9d62 | 1,940,630 | 495,522 | 112,256 | 1,706 | 741.14
ac2cafd | 1,940,102 | 495,522 | 139,520 | 1,686 | 742.98

[Per-response measurements](methods-e02-usage.csv) round command time to
milliseconds. Commands overlapped. Cache reuse differed and elapsed times
include CLI overhead. See the [run record](methods-e02-run.md) for isolation,
warnings, collection faults and timing. The coordinator independently matched
all 24 strings and aggregate input and output usage. The three frozen inputs
matched the scorecard hashes below.

File | SHA-256
---|---
methods-e02-blind.json | e348321a3f49b5216d0cc3f2a3d87dc654692d6a8cf3555fbc07262b23978749
methods-freeze.md | 76ded0c404d116bc80f02b335f5bdea24fc318620fce4e926106729eada30d21
methods-e02-plan.md | ed11895a8108bdeab27c588516ad3e97c28e6c170d7a49446d54c67728929eb0

One sample per cell cannot establish consistency. Results cover the two
frozen guidance bundles only. Later edits, real tool use, service behavior
and release readiness remain outside this study.
