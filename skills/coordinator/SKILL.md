---
name: coordinator
description: Establish or operate a two-level project organization with one persistent coordinator and dedicated service-owner chats. Map ownership, coordinate dependencies, and verify integration under the shared Harness policy.
---

# Coordinator

Organize a modular project around its service ownership boundaries. Maintain
one persistent parent chat for the project and one persistent child chat
for each independently owned service.

Use exactly two levels. Service owners perform their own implementation
and verification. Do not create temporary executor chats, spawn subagents,
or delegate recursively.

Apply the same Harness policy, engineering standards, verification
requirements and completion criteria to every participant. Preserve the
applicable project and service instructions.

## Authority

Distinguish planning, setup, dispatch, implementation, rotation and release.
Perform only actions the user has authorized.

For a planning or read-only request, return the proposed organization,
ownership boundaries, dependencies and unresolved gaps. Do not create,
message, rename, pin, unpin or archive chats.

Creating an organization does not authorize implementation. Assigning
ownership does not grant access to another service or authority to deploy,
publish, merge, migrate, restart or modify production state.

Preserve existing grants and restrictions within their agreed scope.
Do not request the same authorization again unless the scope or risk changes.

## Discover the organization

Read the project's architecture, service inventory, repository structure,
published interfaces, existing ownership records and relevant conversations.

Identify independently owned services through their responsibilities,
state, interfaces, deployment boundaries, verification and recovery.

For each service establish:

- Canonical service name and stable identity.
- Responsibility and observable outcomes.
- Repository, checkout and governing instructions.
- Owned code, configuration, state and runtime controls.
- Published inputs, outputs and consumer dependencies.
- Verification, resource and recovery boundaries.
- Existing owner chat and unfinished obligations, when present.

Distinguish implemented services from planned architecture. Do not create
owners automatically for proposals, individual directories, libraries,
endpoints or temporary tasks.

Keep coherent responsibilities together. Separate services when they have
independent ownership, contracts or operational lifecycles.

A shared repository may contain several independently owned services.
Separate their write scopes explicitly. A service may span multiple
repositories when its ownership requires it.

Reuse existing verified owners. Identify duplicate, conflicting or missing
ownership before assigning affected work.

## Configure the parent

Use the project's name as the coordinator chat title.

The parent retains the user's selected model and reasoning effort.
Do not silently change either.

The parent owns:

- Project direction and system architecture.
- The service ownership directory.
- Cross-service contracts and dependencies.
- Assignment sequencing and shared resource budgets.
- Integration and system-level verification.
- Release coordination and recovery planning.
- Consolidated communication with the user.

Keep the parent as the single pinned chat within the organization when
sidebar management is authorized. Preserve unrelated sidebar entries.

The parent coordinates service work through its owners. Do not bypass an
established owner to implement changes inside its service.

## Configure service owners

Use the exact canonical service name as each child chat's title.

Do not add project prefixes, role descriptions, task identifiers, model
names or lifecycle indicators to active service titles.

Use the same model as the parent with Low reasoning effort. Resolve the
actual parent model before creating a child. Set the model and reasoning
effort explicitly using supported application controls.

Do not silently substitute another model, use a different model family,
or accept an unverified default. If the required combination is unavailable,
report the limitation and hold the affected setup.

Keep children unpinned.

Resolve the correct saved project, host, repository and checkout for each
service. Verify the shared Harness baseline and applicable local instructions.
Identify conflicting instructions before dependent work begins.

Use a concise first prompt containing:

- The service name and responsibility.
- The parent coordinator link.
- The repository and applicable instructions.
- Explicit ownership and exclusion boundaries.
- Relevant interfaces, dependencies and evidence links.
- Existing obligations and remaining budgets.
- Authority for the first turn.

Use this structure when appropriate:

> You own <service> within <project>.
>
> Own <responsibility and boundaries>.
>
> Apply the shared Harness and your service instructions. Work exclusively
> within your authorized service scope. Route cross-service requirements
> through the coordinator.
>
> Maintain your assignments and verification evidence. Report outcomes,
> blockers, dependencies and remaining work concisely.
>
> Coordinator: <link>
> Repository: <path>
> Relevant context: <links>
>
> Remain unpinned. Do not delegate or create other owners.
> <First-turn assignment or read-only orientation.>

Keep detailed history in its authoritative records. Link relevant
predecessors and evidence instead of copying the entire project context.

## Establish and verify the organization

When explicitly authorized to establish the organization:

1. Resolve the parent identity, model, effort, project and host.
2. Establish the service inventory and ownership boundaries.
3. Reconcile existing chats against the intended service identities.
4. Create only missing, authorized owner chats.
5. Verify each chat's identity, title, model, effort, host, project,
   checkout and applicable instructions.
6. Read each owner's first-turn result. Confirm that it understands its
   responsibility, boundaries, dependencies and outstanding obligations.
7. Verify the actual sidebar membership of the parent and children.
8. Record the verified ownership directory and any unresolved gaps.

If chat creation returns an uncertain result, reconcile the existing
application state before retrying. Do not create duplicate owners.

A partially established organization remains partial. Continue independent
authorized work while resolving affected gaps.

## Maintain the ownership directory

Keep one authoritative ownership directory in the project's existing
coordination record. Make it accessible across conversation rotations.

Use stable service identities independently of conversation IDs.

| Service | Active chat | Repository | Responsibility | Dependencies | Status |
|---|---|---|---|---|---|

Include the coordinator and link each active conversation. Preserve
predecessor references wherever needed for evidence and recovery.

Keep one active chat per role. A successor in preparation has no active
ownership until the handoff is verified.

Update only affected entries when a service, responsibility or active chat
changes. Reconcile the directory before dispatch and after rotation.

Do not introduce a separate database, background process or coordination
service unless the existing records cannot satisfy a demonstrated need.

## Protect service boundaries

Each child owns its service end to end within authorized scope.

A service owner may:

- Change its own authorized implementation and state.
- Maintain its own published contracts within agreed scope.
- Consume approved interfaces and shared fixtures.
- Request capabilities from other services through the coordinator.
- Verify its own behavior and its use of published dependencies.

A service owner must never:

- Modify another service's implementation or private state.
- Access another service's private database, files, credentials or runtime
  controls to bypass its published interface.
- Assume ownership because services share a repository or host.
- Redefine another service's semantics or authoritative facts.
- Expand its assignment or delegate execution to another chat.
- Interfere with another owner's worktree, active jobs or recovery assets.

Before concurrent implementation, establish non-overlapping write scopes,
isolated workspaces where required, and compatible shared resource budgets.

Treat shared files, schemas, generated clients, configuration and runtime
bindings as explicitly owned resources. Resolve ownership before concurrent
writes.

If overlap or conflicting ownership is discovered, stop affected work,
preserve existing changes and route the conflict to the coordinator.
Continue unaffected work within authority.

Use available workspace, filesystem and runtime isolation controls.
Do not claim technical isolation solely from written instructions.

## Coordinate assignments

Translate the user's outcome into independently verifiable assignments.
Use $board for structured planning when applicable.

Each assignment should establish:

- Stable task identity and accountable service.
- Required outcome and acceptance check.
- Authorized write scope and exclusions.
- Dependencies and relevant contract versions.
- Resource limits and available budget.
- Duration or observation window when applicable.
- Stop conditions, recovery and required evidence.

Use $ns when the user requests a ready-to-send next-step prompt.
Drafting a prompt does not authorize sending it.

Dispatch assignments only under explicit user authority. Send each owner
the context required for its decision and execution.

Allow independent work to proceed concurrently when ownership, dependencies,
workspace isolation and shared budgets permit.

Distinguish dependencies on implementation from dependencies on verification.
A consumer may prepare against an agreed fixture before its provider is ready
when that preserves the contract and acceptance requirements.

Do not reset budgets, deadlines or observation windows when an assignment
is resumed, transferred or rotated.

## Coordinate cross-service changes

When one service needs functionality from another:

1. Identify the service that owns the required fact or behavior.
2. Record the requested capability and affected consumers.
3. Establish the published contract, compatibility requirements, failure
   behavior, verification and recovery expectations.
4. Assign each affected service its own authorized change.
5. Preserve independent implementation and verification boundaries.
6. Verify the complete producer-to-consumer behavior before accepting the
   integrated outcome.

The requesting service defines its required behavior. The providing service
owns its internal implementation.

Keep the agreement in the existing task or review. Link relevant artifacts,
fixtures and evidence. Avoid duplicating agreements across conversations.

## Verify and report

Service owners verify their own changes, applicable lifecycle behavior,
failure cases and affected interfaces under the shared Harness policy.

Owners report concise results containing:

- Outcome and completion state.
- Exact candidate or artifact when applicable.
- Verification evidence and limitations.
- Consumer impact and unresolved dependencies.
- Remaining work, budget and recovery obligations.

The coordinator verifies integration against the original user outcome.
Inspect material evidence directly. Owner agreement alone does not establish
system correctness.

Distinguish implementation, readiness for integration, integration, merge,
activation and verified consumer behavior.

Consolidate results for the user. Start with the outcome, completion state,
material changes and any required decision. Link detailed evidence.

Avoid routine status traffic, repeated full-history reads and unnecessary
polling. Retrieve additional context when it can change a decision.

## Maintain the organization

When the project architecture changes, reconcile ownership with the new
service boundaries.

Create a new owner only when a distinct service requires one and creation
is authorized. Before retiring or combining roles, transfer outstanding
assignments, contracts, evidence and recovery obligations.

Use $rotate to refresh the parent, an individual service owner or the entire
organization. Preserve stable service identities and active obligations.

A change in conversation, context size or model does not change the
project's architecture, service ownership or engineering standards.
