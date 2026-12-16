# Architecture

Harness is the source-controlled operating policy and skill library for agent
work. [AGENTS.md](../AGENTS.md) governs commitments, authority, hygiene, service
boundaries, verification, delivery, and recovery. Skills provide task-specific
methods. Project repositories and runtimes own their state and direct oracles.

## How a skill reaches the catalog

1. A package under [skills](../skills/) supplies its description and optional
   invocation metadata. The [activation contract](../contracts/skill-activation.txt)
   assigns a profile. The [provenance registry](../contracts/skill-provenance.tsv)
   records custody and controls category order.
2. The [generator](../scripts/skill_catalog.rs) uses the same [profile parser](../scripts/skill_profiles.rs)
   as the [release verifier](../scripts/verify_release.rs). It joins those
   inputs by package name to produce the [inventory](skills.md).
3. The [catalog regression](../tests/test_skill_catalog.py) runs the generator
   in check mode during full verification. A stale inventory fails even when
   the package itself is valid. [Regenerate it](verification.md#skill-inventory)
   after changing a displayed field.

The [installation check](installation.md) compares files on a host. Discovery
checks whether a fresh consumer sees a skill. A real task is needed to evaluate
what the agent does with it.

## Ownership

| Component | Owner and boundary |
|---|---|
| [AGENTS.md](../AGENTS.md) | Shared operating rules; current snapshot must match byte for byte |
| [Policy history](../agents/README.md) | Immutable sequential releases with recorded digests |
| [Skills](../skills/) | Domain methods and selectively loaded references |
| [Blueprint catalog](blueprints/README.md) | Source links and retained descriptions where available |
| [Decisions](decisions/README.md) and [evaluations](evaluations/) | Historical rationale and scoped evidence, not release or activation authority |
| [Canonical verifier](../scripts/verify_harness.py) | Policy, release, package, and regression checks; not proof of downstream behavioral improvement |
| Git and pull requests | Source admission and change review |
| Tasks and project systems | Outcome evidence, unfinished obligations, runtime and recovery ownership |
