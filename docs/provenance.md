# Skill provenance

## Development previews

[Dev Server](../skills/dev-server/SKILL.md) expands the original user-level
`dev-server-link` guidance into a Harness workflow for managing previews.
It uses the project’s own launch tools and any applicable port registry.
The package is separate from the historical attestation below.

## Project coordination

Harness introduced [coordinator](../skills/coordinator/SKILL.md) and extended
[rotate](../skills/rotate/SKILL.md) in the [v028](../agents/versions/v028.md)
policy change. Both workflows were drafted with AI assistance and approved
by the maintainer. This change is separate from the historical attestation below.

## Maintainer attestation

On 2026-12-16 the Harness maintainer confirmed for the public record the
following statement about the 18 skills marked `unknown` in the
[registry at ac2cafd](https://github.com/yevhenx33/harness/blob/ac2cafdeb6fe7f794af3b72fbdc7301531ccb8e0/contracts/skill-provenance.tsv).

> I created all 18 myself or with AI assistance and contributed them under Apache-2.0.

The statement covers exactly these packages at that revision, grouped by
their first admission to Harness main.

| Admission | Packages |
|---|---|
| [Initial tree](https://github.com/yevhenx33/harness/commit/435aa1cea0fd6d34243d3ee563272894f1b63058) | [architecture](https://github.com/yevhenx33/harness/tree/435aa1cea0fd6d34243d3ee563272894f1b63058/skills/architecture), [github](https://github.com/yevhenx33/harness/tree/435aa1cea0fd6d34243d3ee563272894f1b63058/skills/github), [implementation-slice](https://github.com/yevhenx33/harness/tree/435aa1cea0fd6d34243d3ee563272894f1b63058/skills/implementation-slice), [map](https://github.com/yevhenx33/harness/tree/435aa1cea0fd6d34243d3ee563272894f1b63058/skills/map), [read](https://github.com/yevhenx33/harness/tree/435aa1cea0fd6d34243d3ee563272894f1b63058/skills/read) |
| [PR #23](https://github.com/yevhenx33/harness/pull/23) | [anchor-rpc-witness](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/anchor-rpc-witness), [attention-weighted-narrative](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/attention-weighted-narrative), [blueprint-methods](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/blueprint-methods), [budget](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/budget), [contract](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/contract), [current-history-delta](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/current-history-delta), [experience-backward-product-design](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/experience-backward-product-design), [latency-optimization](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/latency-optimization), [me](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/me), [montecarlo](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/montecarlo), [solve-from-first-principles](https://github.com/yevhenx33/harness/tree/88ee93cbcad60f1097ee2abedbd21f8691ff293c/skills/solve-from-first-principles) |
| [PR #50](https://github.com/yevhenx33/harness/pull/50) | [excalidraw](https://github.com/yevhenx33/harness/tree/4c73b90938d4dedcf73f95d82b476fdebb752282/skills/excalidraw), [mockup](https://github.com/yevhenx33/harness/tree/4c73b90938d4dedcf73f95d82b476fdebb752282/skills/mockup) |

## Independent admission evidence

The package links above point to the original trees. Five packages
were already present when history began. [PR #3](https://github.com/yevhenx33/harness/pull/3)
later aligned those workflows. PR #23 tracked twelve existing user-level
packages, including the subsequently removed vector package. PR #50 copied
local packages and refreshed Anchor RPC Witness, already admitted in PR #23.

Git establishes when Harness acquired each package. The maintainer statement
supplies original authorship and contribution terms. It leaves the degree of
AI assistance for each package unspecified.

## Redistribution and scope

The attested contributions use the [Apache License 2.0](../LICENSE).
See [third-party notices](../THIRD_PARTY_NOTICES.md) for separate sources and
terms. The statement covers no other packages or later additions.

The [registry](../contracts/skill-provenance.tsv) uses class `harness` and
`Harness@<full admission commit> (docs/provenance.md)` for these entries.
Catalog tests compare active claims with the frozen registry and admission commits
with first-parent history in a full checkout. Rendering uses local files only.
Preserve this historical scope. New claims require separate evidence and review.
