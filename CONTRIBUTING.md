# Contributing to Harness

For a bug, [open an issue](https://github.com/yevhenx33/harness/issues) with
the release or commit, relevant tool versions, minimal reproduction, expected
result and actual result. Remove credentials, private paths and chat content.
For sensitive concerns, start with [SECURITY.md](SECURITY.md).

## Prepare a change

Read [AGENTS.md](AGENTS.md). Branch from current `main` in a full clone.
Keep the checkout separate from live policy links and installed skills.
Choose the files that own the behavior.

- **Skill** — Keep the full package under `skills/<name>/`. Include a concrete
  trigger and describe the expected result in `SKILL.md`. For a new package,
  register its [profile](contracts/skill-activation.txt) and
  [provenance](contracts/skill-provenance.tsv) under one category. Preserve
  [upstream notices](THIRD_PARTY_NOTICES.md) and document [origins](docs/provenance.md)
  and external dependencies. [Regenerate the inventory](docs/verification.md#skill-inventory).
- **Policy** — Follow the [release procedure](docs/verification.md) and
  [version index](agents/README.md). Historical snapshots stay immutable.
- **Blueprint** — The separate library owns the documents.
  [Refresh the catalog](docs/verification.md#blueprint-inventory) only from a reviewed public revision.

## Submit a pull request

Reproduce the problem, add a focused check where applicable, then run
[full verification](docs/verification.md) from the repository root.
Review the diff, including generated files. Describe the affected task,
observable change, checks run and any gaps. Include recovery steps for changes
that affect existing installations. A merged change still needs a separate
decision to update a host.
