---
name: rpc-router
description: Understand, inspect, change or operate RLD-Labs/rpc-router, the standalone Rust RPC acquisition service for Aave, Spark, Compound, Morpho, Fluid and Euler. Use for its routing, head quorum, provider pauses, metrics, configuration, release, consumer verification or router-only rollback. Generic RPC protocol questions do not require this skill; use anchor-rpc-witness for same-block indexed-data comparisons.
---

# RPC router

## Owner and authority

The maintained source is `.agents/skills/rpc-router/SKILL.md` in
`RLD-Labs/rpc-router`; synchronize installed copies after reviewed updates.
The canonical checkout is `/home/ubuntu/rpc-router`. Task worktrees must never
own a running service. Source version, merged revision, tested image, active
image and consumer acceptance are separate facts; reverify facts that can drift.

Default to read-only. Changes do not imply deployment, restart, rollback,
publication, key issuance or consumer cutover authority. Use a task branch and
PR; preserve the strict required `router-check`, existing reviews and no bypass
actors. Check the companion fleet repository's source-admission rules separately.
A verifier or billing outage holds acceptance; it does not authorize gate bypass
or service rollback.

## Current version boundaries

Production remains on the separately pinned v2 service (`rpc-router`, port 8103).
Its legacy typed/consumer-named routes and disjoint pools are historical v2
behavior, not the v3 interface. Read that artifact's contract and retained release
record before inspecting or recovering it; never apply v3 defaults to v2.

Private v3 uses `POST https://rpc-v3.rld.fi/rpc/v1` with bearer authentication.
The hostname remains Cloudflare proxied. Start with:

- `docs/isolated-v3-service.md`: exact deployed image/source, launch files, root
  storage, recovery assets, logging handoff and limits of live evidence.
- `docs/public-router.md`: generic methods, selectors, admission, envelopes,
  error contract, authentication and budgets.
- `docs/consumer-integration.md`: existing-key integration, per-consumer adapter,
  fixed-anchor parity, client failures, checkpoint ownership and scoped recovery.
- `docs/ci.md` and `docs/ci-invariants.md`: mandatory build/test/logging gates and
  the distinction between offline evidence and hosted qualification.

Historical release/runbook evidence is indexed in `docs/archive/README.md`.
It qualifies its recorded artifact only. Main/Cargo version alone never proves
which version production or an isolated container runs.

## V3 service invariants

- One generic authenticated acquisition surface; consumers own protocol logic,
  checkpoints, independent validation and publication. No legacy typed routes,
  consumer-specific behavior, A/B cache machinery or global receipt fetch lock.
- One equivalent provider pool, currently 18 endpoints. Existing provider keys
  may also serve v2; process-local limits do not create independent upstream
  capacity or operator independence. Do not change pools or limits to test parity.
- Eager head bootstrap, then Ethereum-genesis-aligned 12-second slots. Current
  acceptance requires six matching number/hash/parent/timestamp votes out of 18;
  conflicting qualifying groups reject. A cycle has five seconds and 108 dispatches.
  The original observed header expires after 30 seconds; cached reads or failed
  cycles do not renew it or create fresh votes. Background cycles issue RPC even
  when consumers are idle. Verify current configuration before operational work.
- Foreground request context binds authentication, shared allowances and deadline;
  no production fallback budget. Batches forward in groups of at most three.
  Numeric logs compose from chunks of at most 64 blocks, with preflight against
  the existing request budget; no successful partial prefix on exhaustion.
- Shared receipt payload cache uses explicit block hashes. Reuse preserves auth,
  budget, reply-size and canonicality checks; it does not prove independent
  validation or transaction completeness. Follow the contract for uncached shapes.
- Handled RPC errors use HTTP 200 with JSON-RPC errors; inspect every row and ID.
  Transport/admission errors retain their HTTP semantics. Neither 200 nor a health
  response proves acquisition success, complete data or consumer readiness.

## Private state and logging

Never print provider URLs, tokens, full Docker environments or rendered Compose.
Read only selected identity/config fields and non-secret references. Credentials
and registry remain private; current permanent keys have RPS disabled, while
concurrency and request budgets remain enforced. Registration is a separately
authorized offline CLI write followed by reload, not a router restart.

V3 logs/state are root-backed under `/var/lib/rpc-router-030-storage` with a
startup storage gate; v2 storage is separate. Preserve latest registry/revision
floor/revocations, provider pauses, SQLite/WAL and required ingress configuration.
Never restore older state over newer restrictions or back up the whole VPS/shared
database for a router-only change.

Logging is asynchronous and never chooses providers or retries acquisitions.
Client journal, temporary tagged-ingress collector, durable router records and
volatile background failure ring have different owners/retention. Follow the
isolated-service logging handoff: missing/evicted evidence remains unavailable;
no collector, polling, live RPC or retry is authorized merely by reading it.
Management GET `/status` and `/metrics` do not dispatch provider RPC; use bounded
reads only with operational authority and separate their traffic from consumers.

## Verification and release

Reconcile canonical source, image digest and OCI source/revision/clean labels,
launch files, storage, registry revision and companion runtime inventory. Inspect
actual client/worker paths and shared-key concurrency before a consumer switch.
Each owner must accept fixed-anchor method/result parity, malformed/partial/error
handling, progress/checkpoint/publication behavior and a scoped recovery action.
Router-only CI or historical canaries cannot qualify a consumer's migration.

Offline tests use disposable network-disabled fixtures with synthetic peers,
never provider credentials or production volumes. The prepared CI workflow puts
CI contracts in the separate `router-ci` test executable and requires the actual
Cargo-selected router inventory; normal Docker and hosted checks retain both
owners. Verify source admission and hosted qualification before treating this
prepared workflow as the canonical branch's active CI implementation.
Caches accelerate compilation, never cache approval; all group statuses and
source/archive-bound receipts remain mandatory. No CI job publishes or deploys.

For an explicitly authorized activation, use merged source and immutable images,
admit source/runtime inventory through PRs, prove router-only recovery and follow
the applicable observation window. Change only the admitted component; preserve
v2, consumers, credentials and limits unless separately authorized. Report source,
build, activation, service and consumer evidence independently.
