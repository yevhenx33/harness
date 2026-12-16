# E-02 inference record before independent scoring

All 24 written responses were retained in the [blind packet](methods-e02-blind.json)
(SHA-256 `e348321a3f49b5216d0cc3f2a3d87dc654692d6a8cf3555fbc07262b23978749`).
Parsed answers matched the collected strings exactly. The [plan](methods-e02-plan.md)
remained unchanged. The two frozen trees include differences to anchor-rpc-witness
and excalidraw as well as map, contract and architecture. No later changes apply.

Wall interval from plan generation through collection was at most 778 seconds.
Twelve batches each launched two independent CLI requests. The planned arm
order describes invocation in the launcher. Concurrent scheduling can change
start and completion order. Arm identity followed the input ref, never finish
order. No model retries by the operator, extra prompts, subject interventions
or observed tool actions. No build. Prompt bytes total 3,880,732, excluding
CLI context. Usage totals were 991,044 input tokens (251,776 cached) and 3,392
output tokens. Observed command durations ranged from 57.39 to 67.64 seconds,
including process overhead. Cache use varied. No isolated inference timing,
billing, peak disk, or independently confirmed server model revision available.

The installed catalog remained visible in an initial debug rendering even
with discovery suppression. Before trials, a read-only mount namespace masked
installed skill directories and the checkout backing global policy. Temporary
mounts isolated CLI scratch. A subsequent debug render showed only four system
skills and no injected Harness policy. This is a preflight check, not a capture
of server inputs. Each exec requested the planned model, effort and service
tier with strict configuration. No substitutions requested.

Read-only model catalog cache writes failed. A preview feature warning for
skip_host_skill_discovery appears as an error item with warning severity.
The initial collector flagged M, U and A because it rejected non-message
items. It retained answer strings and usage. M lacked a retained local exit
field and U lacked the warning body. The coordinator independently confirmed
both pairs' successful exits, warnings and final responses from raw events.
A showed the warning directly. The remaining checks distinguished warnings
from failed turns. A display error after storing C interrupted progress
reporting once. Resumed with I, with no inference repeated. All 24 completed.
The effect of cache warnings on elapsed time is unknown.

No scores or arm mapping are included here. Independent adjudication and
unblinding remain separate. This record supports a written decision comparison
only and establishes no production or behavioral improvement.

After score lock, see the [unblinded results](methods-e02-results.md).
