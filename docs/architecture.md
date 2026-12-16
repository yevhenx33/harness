# Architecture

Harness is the source-controlled operating policy and skill library for agent
work. [AGENTS.md](../AGENTS.md) governs commitments, authority, hygiene, service
boundaries, verification, delivery, and recovery. Skills provide task-specific
methods. Project repositories and runtimes own their state and direct oracles.

## Operating model

```text
concrete outcome and authority
  -> outcome-first structural design
  -> incremental-first execution at the owner
  -> integration/invariant verification and scoped performance evidence
  -> two completion passes
  -> authorized delivery and cleanup
```

Prefer sustainable structural solutions over small patches that preserve the
cause. Use keyed/event-driven updates and bound full fallbacks. Prefer isolated
microservices without fragmenting coherent responsibilities. Use one agent;
independent tool calls may run concurrently within the task budget.

Reports start with TLDR and concrete measured before/after/target where available.
Estimates and unavailable values remain explicit. A proposal, passing package
check, merged source, installed package, and observed runtime outcome are distinct.

## Ownership

| Component | Owner and boundary |
|---|---|
| [AGENTS.md](../AGENTS.md) | Shared operating rules; current snapshot must match byte for byte |
| [Policy history](../agents/README.md) | Immutable sequential releases with recorded digests |
| [Skills](../skills/) | Domain methods and selectively loaded references |
| [Blueprint catalog](blueprints/README.md) | Concise retrieval descriptions and source provenance; external documents remain independently owned |
| [Decisions](decisions/README.md) and [evaluations](evaluations/) | Historical rationale and scoped evidence, not release or activation authority |
| [Canonical verifier](../scripts/verify_harness.py) | Policy, release, package, and regression checks; not proof of downstream behavioral improvement |
| Git and pull requests | Source admission and change review |
| Tasks and project systems | Outcome evidence, unfinished obligations, runtime and recovery ownership |
