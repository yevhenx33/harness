# Agent instruction versions

The root [`AGENTS.md`](../AGENTS.md) is the authoritative current policy. Files
under [`versions/`](versions/) are full-content release snapshots, immutable after
admission to `main`. They are named `vNNN.md`, rather than `AGENTS.md`, so they do
not act as nested repository instructions.

## Versions

| Version | Status | Effective date | Original source | Change |
|---|---|---|---|---|
| [`v028`](versions/v028.md) | Current | 2026-12-16 | User-approved two-level project coordination | Allow explicitly authorized coordinator and service-owner chats under one Harness policy |
| [`v027`](versions/v027.md) | Superseded | 2026-12-05 | User-approved rollback of PR #47 | Restore the v025 Communication rules |
| [`v026`](versions/v026.md) | Superseded | 2026-12-05 | User-approved communication refinement | Reduce cognitive load with combined status, material updates, decision requests, and useful follow-up prompts |
| [`v025`](versions/v025.md) | Superseded | 2026-11-18 | User-approved design review refinement | Present evidence upfront for material design changes and proceed directly on bounded fixes with clear acceptance checks |
| [`v024`](versions/v024.md) | Superseded | 2026-11-02 | User-approved structural hygiene consolidation | Outcome-first design, incremental keyed processing, service isolation, one agent, completion passes and scoped profiling |
| [`v023`](versions/v023.md) | Superseded | 2026-11-01 | User-approved delegation default | Default to one executor and delegate for a specific justified purpose |
| [`v022`](versions/v022.md) | Superseded | 2026-10-20 | User timezone preference | Use Kraków local time for all user-facing dates and times, including daylight-saving changes |
| [`v021`](versions/v021.md) | Superseded | 2026-10-10 | Architecture blocker and agent workaround review | Preserve outcomes across attempts, stop at architecture blockers, and require module contracts and cumulative resource budgets |
| [`v020`](versions/v020.md) | Superseded | 2026-10-08 | Backend, reporting, and release preferences | Require Rust backend logic, plain English reports, and backups limited to the changed component |
| [`v019`](versions/v019.md) | Superseded | 2026-09-28 | Production release closeout | Require pull-request source admission and canonical worktrees for manifest-declared production repositories |
| [`v018`](versions/v018.md) | Superseded | 2026-09-19 | Simplified policy and decision capture | Keep the always-applicable core; use optional skills for methods and evidence-backed records for durable choices |
| [`v017`](versions/v017.md) | Superseded | 2026-09-16 | Respect-based commitments and recovery | Preserve existing obligations; separate authority, confidence, and readiness; bind claims to evidence and repair breaches |
| [`v016`](versions/v016.md) | Superseded | 2026-09-09 | Reliability and serviceability integration | Require deterministic mechanical gates, explicit failure states, canonical verification, and minimal maintenance paths |
| [`v015`](versions/v015.md) | Superseded | 2026-09-05 | Task audit and Astra harness refinement | Preserve authorized task continuity, verify consumer outcomes, and scale workflow overhead |
| [`v014`](versions/v014.md) | Superseded | 2026-09-02 | Explicit-only tiered reasoning | Restore the pre-v013 policy and retain tier routing only as an invocable skill |
| [`v013`](versions/v013.md) | Superseded | 2026-09-01 | User-assigned tiered frontier search | Route explicit tiers into effort, blind operators, adjudication, and verification |
| [`v012`](versions/v012.md) | Superseded | 2026-08-30 | Evidence-aware architecture decisions | Preserve material decision lineage, proof state, and revisit triggers |
| [`v011`](versions/v011.md) | Superseded | 2026-08-21 | User-facing concise reporting | Hide routine internal execution details while preserving material risks and decisions |
| [`v010`](versions/v010.md) | Superseded | 2026-08-21 | 50:50 implementation gate | Require five measurable simplicity and five measurable elegance deliverables |
| [`v009`](versions/v009.md) | Superseded | 2026-08-19 | Concise communication format | Make routine agent communication compact without requiring a literal label |
| [`v008`](versions/v008.md) | Superseded | 2026-08-19 | TL;DR communication format | Make routine agent communication compact without weakening evidence or receipts |
| [`v007`](versions/v007.md) | Superseded | 2026-08-17 | Zero-tolerance quality gate | Reject waste and false-success mechanisms at admission |
| [`v006`](versions/v006.md) | Superseded | 2026-08-13 | Harness policy foundation | Consolidate sovereign policy, efficiency, and learning controls |
| [`v005`](versions/v005.md) | Superseded | 2026-08-11 | This archive change | Add full snapshot versioning |
| [`v004`](versions/v004.md) | Superseded | 2026-08-11 | `d765e48` | Add latency performance thresholds |
| [`v003`](versions/v003.md) | Superseded | 2026-08-05 | `74688eb` | Add archived-thread context to mapping |
| [`v002`](versions/v002.md) | Superseded | 2026-08-02 | `92d0955` | Generalize the operating principles |
| [`v001`](versions/v001.md) | Superseded | 2026-07-22 | `435aa1c` | Add initial repository instructions |

Only versions accepted into `main` are official. A release candidate prepares the
next snapshot and index entry on its branch; it may be revised with the root policy
before admission. Current identifies this checkout's policy, not activation or an
official release. Candidate dates are proposed until admission; unrelated branch
experiments do not receive release entries.

## Integrity

```text
v001 a026ba2aeb85f4aab0254a48334b9b30b5c2933783ddcc751b65e0fa242a2cc0
v002 0597f52a5b7afdca3d13e6bee031b4ffa6dbdcc4f82fae753c043369b880dfca
v003 9dcc62e49548e7e7412d49d7c80ee8f50a0c0c7054d26175137ee21df9a209e3
v004 d66e0c6f83441c847a9244b784076de52bfeff277b811b17165c40702f1e9688
v005 8c112459ee721a1b51b9cc5f03e330bc04b09616d8fb40b7c5723904c875c0fc
v006 c2fc8057d072282b5cb7f2f2205f773f21bb983023f5aeecff7556345eec1b0c
v007 702dc03ceffadee86771d81ca7f54666bf869ab7c0ce9b34803740c6f133d13f
v008 1b128f9b88f7acf5e979dbf39b391d7bd4a843073247bc3b9983543189a13d51
v009 097e5512082e70fefc53936372710c20481e82655ca65f9ef94aa2ff97bf7578
v010 bf7685f0873c8310fbff0bb43638782c336c1b9992ccf5995c86c7f9c7e2dd91
v011 e481090ef40e5c5e8fdf7264c58f3fc4abc9268c86b26c51a10b40acea411ffe
v012 dc83714284302740457db4e72cb9e0ac6f14d623098fe8ce17bd85cc5b9caeb5
v013 ebcc0d2f8c6a4a89b4cfaf5a4f8326bc02b099bf13a1acb5ff3ed558c3bb23e4
v014 dc83714284302740457db4e72cb9e0ac6f14d623098fe8ce17bd85cc5b9caeb5
v015 9c39b474cb9c325566fc6e827d2e36d52ffe0c8bdb5a075f64a0c9f11be61e3e
v016 6b74db08fab1f83c88d0ffbffe6043b3a8910fe9514a4497660e3c39f369606c
v017 425b167d7262844be85b4e014fbbe1eb7e1738bf63872beefcf6cd6aa6f17cd8
v018 deb118ce33db695e785494e6a2b0d8948b53bfaceccb42896b161239ca1b887b
v019 93bced8f7bdb6eff76475c2da50e7e09c0c9f3f68544f30c53d6a52fdcf81aa4
v020 1e87bcf2f92bb4c9000b203b8c28cd0f416d6fd7f41c958236f2da59ff5dda10
v021 968657af34675cc08ccec70d539eb27920920a1a910a30ba7f7521523a8fd593
v022 515fe22182cb3a57a81bb393bed6b90464fabdbfbc4b47f8378d69ee2da9d7f4
v023 b3188011d7b997efcba098255d3c8d560a846ffb734504a9e334d29f046f214d
v024 67f140a8f1bed6a06aa8af71b3deb14fd4b76e9d5e8200c19708d8b3926b62f3
v025 6a652665b16c4c5297ca9a6e1262f6b0ac752ea1b92b77a5f6b600de218724be
v026 c904364a61bbc9e90d52d6c794cdc59c1c80cc42f13f1d9c627020c925199dbd
v027 6a652665b16c4c5297ca9a6e1262f6b0ac752ea1b92b77a5f6b600de218724be
v028 bf36856d8429d8777faef618bc3778e361f79b05fdfbdb707f39fb1fe9f1ecc6
```

For every future root-policy change:

1. Assign the next sequential version.
2. Make the policy change in root `AGENTS.md`.
3. Copy the final file byte-for-byte to `versions/vNNN.md`.
4. Add the version here and mark the previous version superseded.
5. Verify the current snapshot with `cmp` and `sha256sum`.

Never modify a historical snapshot. A correction creates a new version.
