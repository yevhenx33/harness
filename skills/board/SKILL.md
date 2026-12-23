---
name: board
description: Plan up to 10 implementation and qualification phases with owners, measurable gates and a mandatory final $clean phase. Use when invoked as $board or asked to organize problems into independently verifiable assignments.
---

# Board

Build a phased Markdown board from the supplied problems and evidence. Planning is
read-only by default. The user dispatches the rows and coordinates integration.

Recover the problems, owners, acceptance checks and dependencies from the
request, prior decisions and available evidence. Ask one focused question only
if a remaining gap materially changes an assignment or its verification.
Keep independent rows actionable. Mark only affected work blocked and name
the missing fact. An API and a UI can share a contract without either task
having to wait for the other.

## Board structure

Start with the objective, exclusions, shared limits and final acceptance criteria.
Show a phase overview with objective, task count, gate and status. For small
boards, use the phase headings as the overview.

Use at most 10 numbered phases for implementation and qualification combined.
Optional Phase 0 is for baseline and planning only. Consolidate related milestones
or split larger plans into independently accepted boards with explicit dependencies.
Preserve all tasks and checks. Always append Structural cleanup as the next
numbered phase outside the limit, even for one task. Four work phases end with
Phase 5 cleanup and ten end with Phase 11 cleanup.

For each phase, state its objective and entry requirements, group tasks by
owner in the table below, then give its completion checklist. Name the gate
and the work it unlocks. Order rows by prerequisite within each owner.

| Problem | Blocker | Invariants | Expected Outcome | Budget (latency, disk, memory, CPU) | Owner | Write Scope | Status |
|---|---|---|---|---|---|---|

- **Problem** gives a stable task ID and states the observed gap. Use one row per
  independently verifiable task and preserve existing IDs when updating a board.
- **Blocker** names what must clear before work or verification can proceed.
  Reference prerequisite row IDs or name the shared resource or decision.
- **Invariants** state what must hold through the affected transitions and failures.
- **Expected Outcome** gives the observable result and acceptance check. Name
  the consumer and its check when acceptance crosses a module boundary.
- **Budget** separates limits, targets, and measured baselines. Use TBD for
  relevant unknowns.
- **Owner** names the module responsible for the behavior or state. Include the
  dedicated Codex chat once the user assigns it.
- **Write Scope** bounds writable paths, contracts, and runtime state. Record
  the dedicated branch and worktree once assigned.
- **Status** records the current state and links to evidence when available.
  Use Proposed, Ready, In progress, Blocked, Ready for integration, or Integrated.

Within each phase, add a numbered **Dispatch order** with
one short line per step. Order work by confirmed prerequisites and resource
constraints. Name the specific gates in the Blocker column. Group parallel
rows only when write scopes, prerequisites and shared budgets allow it.
Distinguish a dependency on verification from a dependency on implementation.


The user assigns each implementation task to a dedicated Codex chat with its
own branch and worktree. The assigned agent works within its row's scope and
records the action, result, evidence, budget used, and next gate after each step.
Where concurrent row edits are unsupported, the agent gives the update to the
user for the shared artifact. Surface scope conflicts and failed gates in the
row. Worktree verification earns Ready for integration with the exact candidate
revision or diff and check results. The user decides what moves to the canonical
branch and when. Check the combined candidate against applicable repository
and consumer gates before integration. Use local checks where permitted.

## Completion gates

Give each gate an accountable owner and a checklist of observable pass conditions.
For each check, specify the workload or scenario, acceptance threshold or expected
behavior, verification method and evidence link when available. Include affected
consumers, failure and recovery cases, and shared resource limits where relevant.
Mark missing criteria TBD and unverified checks pending. Never infer a pass from
task status. Reopen affected checks when their evidence is invalidated.

Distinguish task acceptance, a gate that unlocks dependent work and phase closure.
For example, independently verified capacity can unlock telemetry tests while
credential renewal keeps the resource phase open. A failed gate blocks only its
dependents. Close a phase only after every mandatory check passes and each
remaining obligation is resolved or explicitly deferred by the user with an
owner and next action. Passing a gate grants no new authority.

## Mandatory final phase — Structural cleanup

Plan cleanup as work is added. After required implementation and qualification
gates pass, explicitly invoke `$clean` within the board's scope. Planning this
phase grants no deletion authority. If the skill is unavailable, mark the gate
blocked. Include these tasks and require evidence for each applicable check.

- [ ] Account for every `$clean` inventory category and report coverage gaps.
- [ ] Classify findings and verify ownership, consumers, replacements and recovery.
- [ ] Retire only authorized candidates and independently verify the result.
- [ ] Preserve active dependencies, evidence and recovery assets. Record retained
      exceptions with owner, reason and removal condition.
- [ ] Identify recurring causes and define bounded retention or prevention.
- [ ] Reconcile resource costs against baseline, separate measured savings from
      estimates and requalify affected behavior and recovery.

Keep the gate open for unresolved required checks or blocked mandatory work.
If nothing needs retirement, show the inventory evidence. Complete the board
only when all phases are closed, the cleanup gate passes and the original
acceptance criteria still hold.
