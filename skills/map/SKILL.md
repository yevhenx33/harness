---
name: map
description: Map a named subsystem, protocol, data flow, or dependency chain.
---

# map

Trace only the named scope. Use `untangle` for change propagation.
Stay read-only unless implementation is explicitly requested.

Start with one primary invariant and its authoritative producer. Trace it through
every ownership, storage, interface, asynchronous, and consumer boundary. Treat
derived views and health summaries as consumers or evidence, not owners.

Reuse prior maps and decisions. Recheck drift-prone edges and any affected
by changed inputs, artifacts, configuration, or dependencies. For each material
edge, label it observed, inferred, proposed, or unchecked. Bind observations
to evidence and the checked snapshot or runtime. Cover applicable layers.

1. inputs, events, RPC, and external sources
2. workers, ingestion, and retry/reconciliation paths
3. state, storage, schemas, and materialization
4. serving APIs, current state, closed history, and live tails
5. frontend or downstream consumers
6. operations, health, monitoring, and recovery

For each applicable layer, identify ownership, contracts, consumers, coupling,
invariants, security boundaries, failure modes, and ambiguous or missing edges. Include
resource notes where relevant: CPU, memory, disk, bytes, query/RPC fanout,
retries, rebuilds, copies, queues, concurrency, and failure amplification.

Name each growing dimension (`n` records, `m` edges, `p` partitions, `f` fanout,
`r` retries, `d` delta) and state observed or expected work in those variables.
Mark request-path versus background work, bounded versus unbounded queues,
ordering and idempotency requirements, commit ownership, backpressure, and
partial-failure containment.

Preserve partial and unavailable states rather than inventing completeness.
Distinguish observed edges from inference and stop once the requested map and
material gaps are covered. Identify direct consumer oracles, including initial
state and subsequent updates where relevant, existing checks, and the smallest
independently verifiable next slices. Carry the original requirements and
unresolved gates into any later authorized implementation.

For unknowns, name the smallest resolving owner read or consumer check.
Diagram ownership, ordering, or branching when helpful. Keep edge labels,
evidence and validity limits visible in or beside the diagram. Color alone
is insufficient. Treat supplied annotations as source content. Use interaction
or animation only when exploration or motion helps answer the question.
Presentation cannot verify an edge.
