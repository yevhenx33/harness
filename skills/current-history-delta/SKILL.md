---
name: current-history-delta
description: Design, review, implement, or verify efficient panel analytics using the Current + Selected History + Delta Stream model. Use for chart/info APIs, range selectors, Protobuf and gRPC deltas, rollup-plus-tail assembly, 24h changes, render-churn or memory-growth investigations, and bounded frontend/backend retention.
---

# Current History Delta

## Overview

Use the Current + Selected History + Delta Stream model to keep analytics pages live without repeatedly downloading and re-rendering full page snapshots. Separate latest state, selected history, and live deltas into independently fetched and updated parts of the active view.

## Model

Use Protobuf messages and a service definition as the wire contract. Use native
gRPC for service clients and gRPC-Web for browsers, with a client and gateway
that support server streaming on the deployed path.

| RPC | Call type | Scope |
|---|---|---|
| `GetCurrent` | Unary | Latest scalars, tables, and daily 24h changes |
| `GetHistory` | Unary | Closed rollup rows for one panel and selected range |
| `GetOptional` | Unary, when needed | One expensive or hidden panel requested on demand |
| `Watch` | Server streaming | Live deltas for the selected entity or page |

Define the `Watch` response as a Protobuf message with a `oneof` for the
event payload. Use typed fields owned by the product contract.

| Event | Payload |
|---|---|
| `heartbeat` | Anchor and freshness status |
| `tail.replace` | Series key, open tail rows, and tail revision |
| `current.patch` | Changed current sections and a revision for each included section |
| `history.invalidate` | Panel/range key and history version |

`detail.replace` is an optional product-specific `Watch` event. Include it
only when the product has independently updated detail state. Carry the named
detail key, replacement value, and detail revision. Applying it changes only
that detail state.

Use explicit field presence for sparse patches and distinguish a cleared value
or empty collection from an omitted section. Preserve event ownership when
decoding Protobuf messages into UI state.

## Invariants

- Fetch selected history once per visible panel/range.
- Never refetch a full page snapshot for normal Watch events.
- Apply `heartbeat` to metadata only.
- Apply `tail.replace` by replacing the one open tail for its series, even when the update opens a new bucket.
- Apply `current.patch` only to changed current sections.
- Refetch history only on selector changes or matching `history.invalidate`.
- Load expensive optional streams only when their panel/tab is visible or requested.
- Preserve unchanged array/object identities so chart libraries do not rebuild.
- Derive displayed 24h changes from daily/current-daily data, independent of selected chart range.
- Keep one immutable closed-history array plus at most one replaceable open tail per entity, panel, and resolution.
- Only the message that owns a domain fact may change its identity: `tail.replace` changes its named panel; scalar, detail, status, and unrelated messages do not.
- Bound every retained dimension: active histories, open tails, versions, queues, reconnect timers, listeners, and optional-panel state.

## Consumer State

Caching is prohibited for this feature. This includes application and transport
caches, persistent browser stores, and retained results for inactive views.
Keep only the data the active view needs to render and process its next update.

Apply each delta directly to the affected key. Replace current sections and the
open tail, advance accepted versions, and release superseded values. Keep no
event log, prior snapshots, or inactive panel/range results. On selector change
or view teardown, release the state and work owned by the previous selection. If
delivery outruns processing, bound pending work and resync if required updates
cannot be retained.

## Range Contract

The owning product contract defines history resolution. Prefer selecting or
explicitly decimating existing canonical history over adding durable resolutions.
Declare response transformations. Apply keyed events and deltas to affected
sections while retaining unchanged identities; do not create a second financial
truth for presentation.

Do not mix daily and weekly rows inside one returned series. Send the live in-progress point through `tail.replace` on `Watch` and keep `GetHistory` limited to closed rows. When a new tail opens, replace the prior tail. Use a matching `history.invalidate` when authoritative history closes the prior bucket. While that history is pending, the prior bucket may be temporarily absent. Represent it as missing until the history arrives, then include the closed row exactly once. Once a bucket is known closed from accepted authoritative history, ignore any later tail for that bucket, even with a newer tail revision.

## Consumer Workflow

1. On initial page load, call `GetCurrent` and `GetHistory` for visible panels only. Start `Watch` with a defined handoff from the initial reads.
2. On selector change, fetch only that panel/range and keep other panel data stable.
3. On `heartbeat`, update freshness/status without touching chart arrays.
4. On `tail.replace`, update only the target panel tail.
5. On `current.patch`, merge only patched current sections.
6. On `history.invalidate`, refetch only the matching active history.
7. Rebuild the page from scoped reads only as a recovery path after reconnect failure, schema mismatch, or unrecoverable version gap.

For any live-chart implementation, rerender audit, or browser-memory investigation, read [references/render-identity-and-retention.md](references/render-identity-and-retention.md) before changing code.

## API Design Checks

- Use ordered revisions for each current section, history selection, tail series, and optional detail key. `GetCurrent` supplies the baseline revision for each section. Apply a multi-section patch by comparing each included revision independently. Revisions must be comparable within a declared producer epoch. Ignore updates at or below the accepted revision for that key. Use content hashes only for equality checks.
- Give each logical `Watch` subscription an ordered cursor with a defined successor for each state-bearing event. Bind it to the subscription scope and producer epoch. Track the last contiguous received cursor for arrival gap detection before coalescing. Track the last contiguous processed cursor for reconnect. A heartbeat may report progress without advancing either cursor. Advance the processed cursor as events are applied or accounted for as no-ops, including stale revisions and tails for already closed buckets. A queued replacement accounts for a superseded event only once the replacement is processed.
- Establish the initial cursor with a read-to-stream handoff that covers updates during the initial reads. On reconnect, resume after the last processed cursor. If a cursor is skipped, replay is unavailable, or the epoch changes, stop applying deltas and reestablish the baseline with scoped reads before resuming.
- Identify active history by its selection key, track its accepted revision, and return the selected history on activation.
- Keep response payloads panel-scoped; avoid returning hidden chart panels or all flow windows by default.
- Bound tail payload size.
- Keep daily 24h changes in `current`, not in selected history responses.
- Address optional panels by stable panel keys.

## Performance Budget

Use these targets unless the repo has stricter budgets:

```text
heartbeat                 under 2 KB
tail.replace              bounded to current tail rows only
current.patch             changed sections only
history fetch             one panel and one range only
normal live update        zero full-page snapshot fetches
unchanged chart identity  stable across heartbeat/current-only updates
```

When auditing, report wire bytes at the consumer, row counts by stream, Watch message size, and refetch frequency. For chart consumers, also report which inputs are recreated. For browser consumers, include gRPC-Web framing and any text encoding in wire measurements.

## Completion Gate

Verify at the consumer boundary that:

- heartbeat, scalar, optional detail, and unrelated events leave untouched state unchanged;
- one `tail.replace` changes only its named series, and duplicate revisions and tails for already closed buckets are no-ops;
- normal deltas cause no routine history or full-page refetch;
- reconnect, selection change, invalidation, and consumer teardown have explicit cleanup and recovery behavior; and
- a representative multi-update soak shows bounded retained state and cleanup using the consumer runtime's observables.

For consumers that render charts, verify exact reference identity for untouched
chart inputs and measure actual chart renders or commits where observable.
Report missing render evidence as a verification gap. For browser consumers,
also check post-GC heap, DOM nodes, and listeners. Use runtime-appropriate
retention and lifecycle evidence for non-browser consumers.
