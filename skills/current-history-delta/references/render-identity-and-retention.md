# Render Identity and Retention

Use this reference for charts fed by a server-streaming gRPC or gRPC-Web Watch, rerender audits, and browser-memory work.

## Governing invariant

Closed history is immutable. The live tail is one replaceable value. A message may change only the representation it owns.

```text
heartbeat       metadata only
current.patch   named scalar/table sections only, each with its own revision
detail.replace  named detail state only, when the product defines this event
tail.replace    one named series tail only
history.invalidate  one matching active history only
```

The chart-visible series is `closed history + current tail`, not a growing log of Watch events. Never append every received tail, retain prior snapshots, or rebuild all panel arrays from a current snapshot.

## Minimal frontend representation

For each `(entity, panel, resolution)` retain:

- one immutable closed-history array;
- zero or one open-tail payload;
- the accepted history and tail revisions; and
- one materialized chart array only when the chart library requires it.

Update the chart input only when closed history, the relevant tail, or resolution changes. If the chart requires one combined array, keep only the current array as part of the active view and release the superseded array.

Preserve exact identity for all unaffected series. Avoid broad normalization after every event: normalization that maps or spreads every row is a rebuild even if values are equal.

An equivalent or older tail revision is a no-op. A newer tail replaces the existing open tail, including on bucket rollover. If the previous bucket has yet to appear in authoritative history, leave it missing until the matching history refresh supplies the closed row. If history closes the bucket still held as the open tail, discard that tail when accepting the closed row. Ignore any subsequent tail for a bucket known closed from accepted authoritative history, even with a newer revision. It is a processed no-op.

## Render boundary

Keep unchanged chart inputs stable, including static series, legends, domains,
formatters, and callbacks. Compute derived rows only when the relevant source
or selection changes. Use the framework's update boundary or an equivalent
subscription so scalar updates can refresh their own view without triggering
a chart commit.

## Active state and lifecycle

Caching is prohibited. Retain only the current state required by the active
view and discard it when the owning view, panel, or selection becomes inactive.

- Open tails: replace the prior tail for the same key. Retain one per active series.
- Selected history: hold the active series only. Fetch again when the panel or range is selected again.
- Optional panels: fetch on demand and release their state when inactive.
- Ordering: retain only accepted revisions, the last contiguous received and processed Watch cursors, and bounded recovery metadata.
- Watch queues: bound pending work. Coalesce only events whose newer value fully supersedes the older one for the same key. Resync if required updates cannot be retained.
- Timers, listeners, and connections: cancel or detach superseded work on reconnect, dependency change, and view teardown.

Apply updates to the affected key and release superseded values after each
update. Keep stale or unavailable data explicit.

## Merge and ordering rules

Reject stale or duplicate revisions before allocating replacement view state. Compare and apply each section revision independently in a sparse current patch, keeping untouched charts stable. Do not derive a chart tail from `current.patch` when an explicit `tail.replace` exists; that produces duplicate work and split ownership.

Check each new state-bearing event against the last contiguous received cursor before coalescing. Ignore replayed positions already received on that stream. On reconnect, initialize the received cursor from the last contiguous processed cursor and release pending work from the superseded stream. Advance the processed cursor across contiguous events only after their updates have been applied or accounted for. A stale per-key revision or a tail for an already closed bucket counts as a processed no-op. A coalesced event is accounted for when its replacement is processed. A jump in a per-key revision alone does not establish a stream gap. On a cursor gap, epoch change, schema mismatch, or ambiguous ordering, stop applying deltas and use the defined resync path. A reconnect must not allow a superseded stream, unary call, or timer to commit after its replacement owns the page.

## Direct verification

Use strict identity tests as the primary cheap oracle:

1. Prime the page with closed histories and open tails.
2. Apply heartbeat and scalar events, plus a detail replacement when the product defines one.
3. Assert that each chart still receives the same data reference.
4. Apply a tail for one panel and assert only that panel changes.
5. Replay the same/older tail and assert the whole update or named series is unchanged.
6. Open a new tail bucket before closed history arrives. Assert that only one open tail remains and the prior bucket is missing until history fills it. Then deliver the closed row and assert it appears exactly once. Also check the reverse arrival order, then deliver a newer tail revision for the now-closed bucket and verify the closed row remains the only value for that bucket.
7. Deliver a state-bearing event past the expected cursor and verify it cannot commit before resync. Reconnect from the processed cursor and verify replay or scoped recovery establishes a valid baseline.
8. Process a stale per-key revision at the next expected cursor and verify the next event applies without a false gap. Repeat with coalesced events. Let event 11 arrive while event 10 is still queued and verify that no gap is raised. Reconnect before either is processed and verify that replay resumes after event 9.
9. Apply a current patch with one stale section revision and one newer section revision. Verify that only the newer section changes and chart inputs keep their references.

Also verify the actual render boundary. Use a chart render/commit counter or the frontend runtime’s profiler. DOM mutation counts can support the result but can miss canvas work or count unrelated UI.

For any consumer, use a representative soak to verify stable retained state and release of subscriptions and pending work on teardown. Use the runtime’s retention and lifecycle measurements. For a browser consumer, also:

- observe multiple heartbeats, current patches, tail replacements, and any supported detail replacements;
- count unexpected `GetHistory` and `GetCurrent` calls;
- record Watch event types, browser wire bytes including gRPC-Web framing and any text encoding, and panel fanout;
- sample post-GC browser heap and retained-object evidence, not RSS alone;
- confirm DOM node, document, listener, timer, and connection counts stabilize; and
- leave or close the view, then confirm subscriptions and retained state are released.

Do not claim "no leak" from a short flat sample. State the duration, event counts, garbage-collection method where applicable, baseline/final values, and what remains unobserved. A successful build or successful RPC status proves neither render efficiency nor retention correctness.

## Expected report

Report the owner and identity rule, which messages changed which panels, unary refetch count, actual chart commits when observable, retention and lifecycle measurements, including post-GC memory and DOM/listener trends for browser consumers, ordering/recovery behavior, and any unverified boundary. Separate fixed computational churn from demonstrated retained-memory leakage.
