# Harness

Harness is a collection of [agent skills](docs/skills.md) and a versioned
[operating policy](AGENTS.md). Use one skill to guide a task, or adopt the
policy to set shared rules for changes, verification and recovery.

## Quickstart

With Git and Python 3.11 or 3.12, run these checks in a new directory.
They use the Python standard library and leave your agent configuration alone.

```sh
git clone https://github.com/yevhenx33/harness.git
cd harness
python3 scripts/verify_policy.py
python3 scripts/blueprint_catalog.py
```

Look for `policy-integrity: ok` and `blueprint-catalog: ok`. The first checks
policy snapshots and local links. The second checks the saved catalog against
its manifest. “Source freshness unchecked” is expected for this offline check.

Try [map](skills/map/SKILL.md) without installing it. Open the checkout in
your coding agent and give it this task.

> Read skills/map/SKILL.md and follow it to trace how a skill gets from
> contracts/skill-activation.txt into docs/skills.md. Identify which check
> catches stale output. Keep the investigation read-only.

Compare the answer with the [architecture](docs/architecture.md). For repeated
use, see [installation and discovery](docs/installation.md).

## Explore and contribute

- Browse [design blueprints](docs/blueprints/README.md), [decisions](docs/decisions/README.md)
  and [evaluation results](docs/evaluations/).
- [Contribute a change](CONTRIBUTING.md) or [run the full checks](docs/verification.md).
- [Report a bug](https://github.com/yevhenx33/harness/issues) or follow the
  [security reporting instructions](SECURITY.md) for sensitive concerns.

## License

Harness is licensed under [Apache-2.0](LICENSE). See [package provenance](docs/provenance.md)
and [third-party notices](THIRD_PARTY_NOTICES.md) for attribution and applicable upstream terms.
