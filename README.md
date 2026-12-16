# Harness

Harness gives coding agents a shared [operating policy](AGENTS.md) and a
[library of skills](docs/skills.md). Use it to define what an agent may
change, choose a method for the task, and check the result.

For example, use [map](skills/map/SKILL.md) to trace who owns a failing data
flow. Once a fix is authorized, [implementation-slice](skills/implementation-slice/SKILL.md)
guides the change and its verification.

## Quickstart

With Git and Python 3.11, check policy history, local links and the retained
blueprint catalog without installing anything.

```sh
git clone https://github.com/yevhenx33/harness.git
cd harness
python3 scripts/verify_policy.py
python3 scripts/blueprint_catalog.py
```

[Installation and discovery](docs/installation.md) covers profile selection,
installed files and fresh session discovery. [Full verification](docs/verification.md)
runs on Linux with Rust, Cargo, Git history, GNU `timeout` and `jq`.

## Contribute

Start with the [architecture](docs/architecture.md) and [decision records](docs/decisions/README.md).
Keep each skill in `skills/<name>/`, declare its [profile](contracts/skill-activation.txt),
record custody under one category in the [provenance registry](contracts/skill-provenance.tsv),
and [regenerate the inventory](docs/verification.md#skill-inventory).
Include a concrete task, the expected behavior and evidence for the change.
Policy changes also require a new [versioned snapshot](agents/README.md).

Explore the [blueprint catalog](docs/blueprints/README.md) for design methods
and [evaluations](docs/evaluations/) for prior comparisons and their limits.

[Apache License 2.0](LICENSE)
