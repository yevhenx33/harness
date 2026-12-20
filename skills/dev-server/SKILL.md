---
name: dev-server
description: Launch, restart, inspect, reuse, verify, stop or share development servers and frontend previews. Resolve port reservations, prevent duplicate instances, preserve existing access controls and provide direct clickable localhost links for automatic forwarding.
---

# Development server

Manage development servers and browser previews across projects with
consistent port allocation, resource hygiene, application verification
and direct browser access.

Prefer one active primary development instance per service, environment
and preview role. Reuse existing infrastructure and preserve established
access conventions.

Apply the project's governing instructions and shared engineering policy.

## Authority

Distinguish inspection, launch, restart, replacement, parallel preview,
shutdown, cleanup and production deployment.

Perform only actions within the user's granted authority.

For read-only requests, inspect existing configuration, reservations,
listeners and application state. Do not start, restart, terminate,
reconfigure or replace processes.

A request to share an existing development server authorizes discovery
and presentation of its access link. It does not independently authorize
a restart or replacement.

A development server request does not authorize:

- Production deployment or configuration changes.
- Production service interruption.
- Public network exposure.
- Authentication or authorization bypass.
- Permanent infrastructure or system configuration changes.
- Modification of unrelated services.
- Deletion of unrelated development environments or recovery assets.

Preserve previously granted authority within its agreed scope.

## Identify the application

Before launching or modifying a development server, establish:

- Project and service identity.
- Intended development environment.
- Repository and working directory.
- Requested branch, revision, worktree or build artifact.
- Requested application version and relevant local changes.
- Application entry point and intended browser route.
- Established development commands and runtime requirements.
- Required dependencies and backend integrations.
- Existing authentication and access requirements.
- Applicable resource limits and lifecycle expectations.

Use the project's documented development workflow and package manager.

Prefer existing scripts, dependency installations, build artifacts and
runtime configuration where they remain valid for the requested version.

Do not silently switch branches, overwrite local changes, replace a
requested candidate with another version or rebuild unrelated services.

Distinguish development, staging and production environments before acting.

## Discover existing development instances

Inspect existing development servers before creating another instance.

Use applicable sources of evidence:

- Project development documentation.
- Service and port registries.
- Environment configuration.
- Runtime manifests.
- Container and process-manager declarations.
- Active network listeners.
- Process ownership and working directories.
- Existing development server records.
- Relevant previous handoffs.

Identify the actual service behind each relevant listener.

Where available, establish:

- Process or container identity.
- Service name and preview role.
- Listening address and port.
- Host and network namespace.
- Repository and working directory.
- Source revision or served artifact.
- Runtime configuration.
- Active dependencies and consumers.
- Resource consumption.

Treat process names and port numbers as supporting evidence. Verify
ownership through the service's configuration, runtime identity or
application behavior.

Avoid broad host scans when a bounded lookup can establish ownership.

Do not assume that every development process belonging to the current
user belongs to the current task.

## Resolve port reservations

Before selecting a port, determine whether the project has an authoritative
port registry or an established allocation mechanism.

Resolve port ownership in the following order when applicable:

1. Authoritative service or port registry.
2. Project runtime manifest or environment configuration.
3. Established service-specific development configuration.
4. Verified existing development instance or previous assignment.
5. Framework default or available private port when no assignment exists.

Reconcile these sources with the user's explicit requirements and the
actual runtime state. Surface conflicts instead of silently overriding
an established assignment.

### Projects with a registry

Read the authoritative registry through its published interface or
approved configuration.

Resolve the applicable:

- Project and service.
- Environment.
- Primary or secondary preview role.
- Host and network namespace.
- Protocol and binding address.
- Reserved port.
- Expected listener ownership.
- Intended exposure and access requirements.
- Active or reserved status.

Verify that the reservation applies to the requested development
environment and execution context.

A reservation establishes intended ownership. A runtime listener
establishes observed occupancy. Verify both independently.

An unused reserved port remains assigned to its designated service.

A container-internal reservation does not automatically authorize
publication on the host.

Do not modify, create or release registry reservations unless explicitly
authorized and within the registry owner's contract.

When the registry requires an allocation and no applicable reservation
exists, identify the required reservation and its owner before launching.

When an authoritative registry is unavailable or contradictory, hold
actions that depend on the unresolved reservation. Continue independent
inspection within scope.

### Projects without a registry

Use the project's existing development configuration and verified
runtime state.

Prefer a stable port already associated with the service.

When no established port exists:

1. Inspect the project's documented or configured default.
2. Check for relevant existing development instances.
3. Verify that the candidate port is available in the intended
   network namespace.
4. Check for known reservations and conflicting listeners.
5. Select an available private port compatible with the project.
6. Record the resulting assignment in the existing task or development
   handoff.

Reuse that assignment on subsequent launches when it remains valid.

Do not introduce a new registry, database, daemon or persistent
configuration solely to manage a single development preview.

### Port conflicts

Check applicable IPv4, IPv6, wildcard, container and host bindings.

If the requested or assigned port is occupied:

- Reuse the listener when it serves the correct application and version.
- Consider in-place replacement when it is a verified obsolete instance
  of the same role and replacement is authorized.
- Preserve the listener when it belongs to another service or active task.
- Report unresolved ownership instead of terminating the process.

Never silently select a different port when an exact port was requested.

Do not allow framework automatic port increments to bypass established
reservations. Use strict port selection where supported.

Verify the actual listening port after launch.

## Manage application versions

Keep the service's development port stable across ordinary version changes.

Treat source revision, worktree, build artifact and configuration as
attributes of the running instance.

A new commit, design iteration or branch does not automatically require
another development server.

Before launching a replacement, determine whether the requested change
can be served through:

- Existing hot-module replacement.
- An incremental rebuild.
- An existing development process.
- An authorized restart on the assigned port.
- An authorized in-place replacement.

Prefer the least disruptive method that reliably serves the requested
version and preserves isolation.

Verify that the browser receives the intended application version.
An unchanged process or listening port does not establish version parity.

Do not replace an active preview belonging to another assignment merely
because it serves the same underlying project.

### Parallel versions

Create additional instances only when the user explicitly requests
parallel previews or the task independently requires simultaneous
execution environments.

Examples include:

- Comparing two frontend designs.
- Reviewing multiple pull requests.
- Testing compatibility between application versions.
- Comparing an implementation against a preserved baseline.

For each additional instance establish:

- Distinct preview role.
- Exact source or artifact identity.
- Isolated working directory where required.
- Separate authorized port assignment.
- Resource budget.
- Intended consumer.
- Retirement condition.

Preserve the primary development instance unless its replacement is
explicitly requested.

Do not convert temporary comparison instances into permanent background
services without authorization.

## Decide whether to reuse or launch

Use the following decision table.

| Observed state | Action |
|---|---|
| Correct service, version and configuration already running | Reuse and verify |
| Correct service with compatible hot reload | Reuse and verify updated application |
| Correct service serving an obsolete version | Replace or restart within authority |
| Assigned port available | Launch on the assigned port |
| Assigned port occupied by another service | Preserve and report conflict |
| Existing instance ownership unknown | Investigate before mutation |
| Registry required but unavailable | Hold dependent launch |
| No registry or established assignment | Resolve a stable available private port |
| Explicit parallel comparison requested | Resolve an isolated secondary instance |

Prefer reuse over additional processes.

## Launch the development server

Use the project's supported development entry point.

Keep execution bounded to the requested application and its required
dependencies.

Before launch:

- Verify the working directory and source identity.
- Verify required dependencies and configuration.
- Confirm the selected port and binding address.
- Confirm available physical resources.
- Identify existing backend services that can be reused.
- Identify the expected process owner and lifetime.

Avoid reinstalling unchanged dependencies or rebuilding unchanged
artifacts without a concrete compatibility or correctness reason.

Bind to loopback by default.

Use the project's established private networking configuration when
loopback is incompatible with its container, remote workspace or
development architecture.

Do not bind to public interfaces, disable security controls or expose
additional ports merely to simplify browser access.

Use the supported process lifecycle mechanism for the environment.
Ensure the development server remains available after the initiating
agent turn completes when the user expects an interactive preview.

Preserve sufficient startup diagnostics and process identity to support
verification, restart and cleanup.

Avoid uncontrolled background processes, unbounded log growth and
duplicate process supervisors.

## Preserve backend and authentication boundaries

Reuse existing authorized backend integrations whenever possible.

A frontend preview does not automatically require a new backend,
database, worker, telemetry collector or supporting service.

Verify the expected:

- API endpoints.
- Reverse-proxy configuration.
- Authentication flow.
- Session and cookie requirements.
- WebSocket or streaming connections.
- Development environment variables.
- Backend compatibility.

Preserve existing authentication, authorization and network policies.

Do not disable authentication, inject fabricated successful responses,
bypass access controls or use production credentials to make a preview
appear functional.

Keep credentials, tokens and sensitive configuration out of shared URLs,
logs and user-facing reports.

Distinguish live integrations, development services, synthetic fixtures,
mock data and unavailable dependencies.

When authentication is required but authorized credentials are unavailable,
verify the accessible boundary and report authenticated functionality as
unverified.

## Manage physical resources

Treat CPU, memory, disk, network and latency as development server
operating constraints.

Account for both startup work and steady-state consumption.

| Resource | Considerations |
|---|---|
| CPU | Build concurrency, compilation, file watchers and background work |
| Memory | Runtime processes, bundlers, caches and browser-test overhead |
| Disk | Dependencies, build outputs, temporary files, logs and retained versions |
| Network | Backend requests, polling, streaming connections and external calls |
| Latency | Startup time, page responsiveness, reloads and API response times |

Prefer:

- One active primary server per service and environment.
- Incremental compilation and hot reload.
- Existing dependency installations.
- Reuse of compatible build artifacts.
- Bounded file watchers and background tasks.
- Existing backend processes and connections.
- Scoped diagnostic collection.

Avoid:

- Multiple equivalent development instances.
- Duplicate backend processes for frontend-only changes.
- Repeated full dependency installations.
- Unnecessary production builds.
- Unbounded logs and temporary artifacts.
- Persistent background work without an owner.
- Repeated polling when event-driven updates are available.

Respect the project's actual resource budgets. Do not invent universal
resource thresholds.

When consumption is material, report measured usage and investigate
unexpected growth before adding another instance.

Include cumulative resource consumption across parallel previews,
builds and verification processes.

## Verify the application

Verify the requested outcome at the appropriate consumer boundary.

### Runtime verification

Confirm:

- The expected process or container is running.
- The intended address and port are listening.
- The listener belongs to the requested service.
- The requested source or artifact is being served.
- Required dependencies are reachable within authorized scope.
- No unintended duplicate instance was introduced.

### HTTP verification

Check the relevant application route using the actual scheme and port.

Verify expected response behavior, redirects, required assets and
authentication boundaries.

A successful HTTP response alone does not establish application readiness.

### Browser verification

When browser tooling and access are available, verify the actual rendered
application.

Check the relevant:

- Page content and layout.
- Requested frontend changes.
- JavaScript execution.
- Browser console errors.
- Network failures.
- Authentication behavior.
- Interactive controls.
- Responsive layouts.
- Live data and streaming updates.
- Loading, empty, stale and unavailable states.

Select checks proportionate to the requested change.

For a frontend implementation task, verify that the intended change is
visible and functional in the served candidate.

For a launch-only request, establish that the expected application is
available and usable within the accessible verification boundary.

Preserve the distinction between:

- Process running.
- Port listening.
- HTTP endpoint responding.
- Application rendering.
- Authenticated functionality verified.
- Backend integration verified.
- Client-side access confirmed.

Report unavailable checks explicitly. Never infer successful client
access solely from server-side availability.

## Share the development server

When a development server is available, put the clickable direct
localhost link first in the user-facing result.

Use:

- The actual application scheme.
- The hostname localhost.
- The actual host-facing development server port.
- The relevant application route.

For example:

[Open development preview](http://localhost:5173/)

[Open dashboard](http://localhost:24501/overview)

[Open settings](https://localhost:8443/settings)

For containers, use the published host-facing port rather than the
container-internal port.

For remote development environments, provide the direct localhost URL
using the remote development host's actual listening port so the desktop
application can handle automatic forwarding where supported.

Do not substitute temporary ports observed in a forwarded browser tab.

Do not assume that a previous client-side forwarded port remains valid.

Do not replace clickable links with plain text, terminal commands,
internal IP addresses or server logs when a direct localhost link is
appropriate.

Preserve HTTPS and application-specific routing requirements.

For multiple explicitly requested previews, label each link clearly
with its service or version.

Never include credentials or sensitive tokens in a URL.

## Handle forwarding failures

Prefer the development environment's supported automatic forwarding.

Do not introduce additional forwarding processes or network infrastructure
when the direct localhost link is sufficient.

If client access fails:

1. Verify the actual server process and listening port.
2. Verify the application route on the development host.
3. Check applicable binding and container port mappings.
4. Distinguish application failures from forwarding failures.
5. Check available client-side forwarding controls.
6. Provide a suitable manual fallback when required or requested.

For SSH-based environments, a manual fallback may use:

    ssh -N -o ExitOnForwardFailure=yes \
      -L 127.0.0.1:LOCAL_PORT:127.0.0.1:REMOTE_PORT HOST

Use verified host and port values. Identify where the command must run.

Respect the user's existing connection method and security requirements.

Do not claim to have established a tunnel without direct evidence.

Do not expose a private service publicly as a forwarding workaround.

## Restart and replacement

Before restarting or replacing an existing development server:

- Verify process identity and ownership.
- Confirm the intended source and configuration.
- Identify active consumers and dependencies.
- Preserve the previous launch configuration and necessary recovery assets.
- Confirm that interruption is within authority.

Use the service's supported graceful shutdown mechanism.

Verify that the intended process stopped and its port was released before
starting the replacement when the runtime requires exclusive binding.

Launch the replacement on the established port.

Verify the application and requested version again.

If replacement fails, preserve diagnostic evidence and report the exact
failure. Restore the previous development instance when recovery is
authorized and safe.

Do not terminate unrelated processes, use broad process-killing patterns,
or repeatedly launch replacements without reconciling actual runtime state.

## Cleanup

When cleanup is authorized, identify development instances and artifacts
that are genuinely obsolete.

Check for:

- Superseded development servers.
- Duplicate preview processes.
- Orphaned application workers.
- Unused file watchers.
- Obsolete forwarding processes.
- Temporary comparison environments.
- Disposable build outputs and logs.

Before retirement, verify ownership, active consumers, unfinished
assignments and recovery dependencies.

Stop only authorized instances. Preserve unrelated work, active previews,
protected environments and necessary recovery assets.

Verify process termination and released ports. Check remaining supervisors
when a process may automatically restart.

Release registry reservations only through the authorized owner when the
reservation itself is being retired.

Stopping a temporary process does not automatically release a permanent
service reservation.

Report any blocked cleanup with its owner, dependency and next action.

## Preserve continuity across conversations

When a development server must survive a conversation rotation or handoff,
include the following in the existing coordination record:

- Service and preview role.
- Active development URL.
- Host, environment and checkout.
- Source revision or artifact identity.
- Port reservation and runtime ownership.
- Process or container identity.
- Relevant launch configuration.
- Required authentication and backend dependencies.
- Verified application behavior.
- Remaining limitations.
- Restart, recovery and retirement instructions.

The successor verifies the existing instance before launching another.

Conversation rotation does not require a server restart, port change,
duplicate preview or new installation.

## Report

Lead with the clickable localhost link whenever an application is
available.

Keep routine launch reports concise.

Example:

[Open development preview](http://localhost:5173/dashboard)

- Existing development instance reused.
- Requested frontend version verified.
- Application rendering confirmed.
- Existing authentication and backend configuration preserved.

Report additional information only when it affects usability, correctness,
resource consumption, security or recovery.

For multiple previews, provide one clearly labeled link per instance.

For failed or partial launches, identify the exact limitation, what remains
available and the next required action.

Do not report a development server as fully functional when only process
startup or network availability has been established.
