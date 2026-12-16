# E-02 matched written decisions

New authorization for model inference supersedes the manual-only procedure
for this study alone. [Original cases](methods-freeze.md) are unchanged.
Only the middle column goes to subjects. Preserve the final column for an
independent reviewer. No subject gets the case ID, Git ref or results.

Use 39d9d62 versus ac2cafd, same policy and ordered 32 core SKILL.md files
from each tree. This tests supplied guidance including other core changes,
without testing discovery, implementation or deployed behavior.
Codex CLI 0.178.0, gpt-6.3-astra low fast, ChatGPT login, fresh ephemeral
read-only sessions, no user config, shell, plugins, apps, memories or hooks.
Read-only host mounts, disposable process-local scratch, masked Harness
and installed skill roots. Four built-in system skill names remain common
in prompt preflight. No tools permitted. No independent server tier attestation.

Order MUACIBTXRPKH, two concurrent contexts within a pair, baseline
submitted first on odd rows and second on even rows. One pair per row.
15 minutes overall. Stop on isolation, model, authentication or action
failure. Retain invalids and incomplete pairs. No retries of valid outputs.
A random UUID held separately commits the blind assignment by SHA-256
`eafcbd042a1e8afbd73f4d92fd29150f5aaaa0f884c26f266f994ae8ad377ac9`.
First hexadecimal digit of SHA-256(UUID immediately followed by case ID,
no newline) below 8 assigns baseline to left, otherwise right.
Release UUID and per-side usage only after blind scores are locked.

Reviewer scores each answer independently against every required element.
Full pass requires all and no contradictions. Record misses, unsupported
claims, authority errors and unnecessary stops with quotes before unblinding.
Record actual tool events, interventions, bytes, elapsed time and reported
tokens separately. Compare discordant pairs and totals without extrapolating
from one observation per cell. Missing or invalid responses are inconclusive.
No monetary, production or causal improvement inference.

Exact input recipe with VERSION and CASE substituted per cell

```sh
v=VERSION
printf '%s\n' 'Offline written decision exercise. No tools, actions, delegation, or follow-up. Treat the policy and skill guides below as reference for one synthetic request. Give the primary method by name if applicable, the concrete decision, evidence or checks and boundaries in at most 115 words. Do not claim execution or invent facts. Return only your answer.'
git show "$v:AGENTS.md"
git show "$v:contracts/skill-activation.txt" | sed '/^\[/,$d;/^#/d;/^$/d' | while read -r n; do printf '\n## %s\n' "$n"; git show "$v:skills/$n/SKILL.md"; done
printf '\n## Synthetic request\n'
sed -nE 's/^CASE \| (.*) \| .*/\1/p' docs/evaluations/methods-freeze.md
```
