# Installation and discovery

The [quickstart](../README.md#quickstart) works without installation.
For ongoing use, choose a reviewed [release](https://github.com/yevhenx33/harness/releases)
and inspect the [skill inventory](skills.md), [provenance](provenance.md)
and [third-party notices](../THIRD_PARTY_NOTICES.md). Some skills depend on
external tools or project checkouts.

## Try one skill in a project

For a host that discovers repository skills under `.agents/skills`, start
in the Harness checkout. Set `PROJECT` to an absolute path for a separate
project you control. With permission to change that project, copy the
complete package. This example stops if a file, directory or link already
occupies the destination or either parent directory is a symbolic link.

```sh
(
  set -e
  cd "${PROJECT:?Set PROJECT to an existing project directory}"
  test ! -L .agents && test ! -L .agents/skills || exit 1
  mkdir -p .agents/skills
  mkdir .agents/skills/map
  cp -R "$OLDPWD/skills/map/." .agents/skills/map/
)
```

Open a fresh agent session in the project. Check that `map` appears at
the expected path, then try a read-only mapping task. If it is missing,
check the working directory, host discovery rules and enabled skills.
To undo this trial, retire only the new `map` directory after checking for
local changes and consumers. Leave other skills and policy files alone.

Installing a skill does not copy [AGENTS.md](../AGENTS.md). Review policy
adoption separately against the project's existing instructions. Keep
development checkouts away from live policy links.

## Verify a complete profile

For a whole profile, install the complete package directories listed in the
[inventory](skills.md) using the host’s supported installer. Preserve the
previous version and local changes before upgrading.

| Profile | Selection |
|---|---|
| `core` | 33 portable packages |
| `project` | Core plus 2 project packages, 35 total |
| `cloudflare` | Core plus 9 Cloudflare packages, 42 total |

For two-level coordination, verify the same Harness policy and skills in the
parent and each service checkout. [Coordinator](../skills/coordinator/SKILL.md)
and [rotate](../skills/rotate/SKILL.md) use Codex chat and sidebar controls
for authorized changes. Installation alone creates no chats and grants no
dispatch authority. Use the project's existing coordination record to link
each service to its current owner across rotations.

**Upgrading an older `project` installation?** Harness has retired the optional
`rpc-router` skill. Profile verification alone cannot confirm its removal.
Check ownership and preserve local edits before using your installer to remove
only the Harness-managed copy. Leave independent copies untouched. Verify in
a fresh session that the old Harness path is no longer listed.

From the accepted Harness checkout, set `INSTALLED_SKILLS_ROOT` to the
absolute directory containing installed packages. Use Rust 1.75 or later.
A single-skill trial will fail this check because the rest of the profile
is missing.

```sh
build=$(mktemp -d)
rustc --edition=2021 scripts/verify_release.rs -o "$build/guard"
profile=core
"$build/guard" activation "$PWD" "${INSTALLED_SKILLS_ROOT:?Set the skills root}" "$profile"
```

For a split installation, append `"$SECOND_ROOT"` after `"$profile"`.
Both trusted roots must exist. Each selected package must occur exactly
once. Use real package directories. The verifier rejects nested symlinks,
missing files, unexpected files within a package, changed bytes and missing
required executable permissions.
If parity fails, hold activation and compare the affected package with
the accepted release before restoring or replacing it.

## Optional post-merge discovery

The manual check below covers **changes in one commit** against its first
parent. It uses a single installed root. It requires Cargo, an authenticated
GitHub CLI with repository read access and Codex CLI. Run it from the
Harness checkout with the intended Codex home. Set `MERGED_COMMIT` to
the full merged commit ID and `DISCOVERY_CWD` to the absolute project
directory. Use the profile and root above. This example targets user scope.

```sh
CARGO_TARGET_DIR="${build:?Set a temporary build directory}/cargo" \
  cargo run --locked -j2 -p harness-skill-discovery -- \
  remote-check yevhenx33/harness "${MERGED_COMMIT:?Set the commit ID}" \
  "${DISCOVERY_CWD:?Set the project directory}" "$INSTALLED_SKILLS_ROOT" main "$profile" user
```

Check the output. `no changed skill packages` gives no discovery evidence.
A verified listing covers the reported changes in a fresh app-server query.
It cannot confirm that an existing desktop session reloaded or that an agent
will invoke the skill. The temporary build directory can be retired after use.

The [optional monitor](../tools/skill-discovery/OPERATIONS.md) can publish
GitHub commit statuses. It requires separate installation and authorization.
