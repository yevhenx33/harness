---
name: mockup
description: Use when the user tags $mockup or asks to prototype a UI, API payload, schema shape, dashboard, data panel, fixture, or non-production workflow before implementation. Use to validate ergonomics, payload shape, and computational cost without committing production architecture.
---

# Mockup

Use this skill to validate shape and usability before production implementation. Keep mockups clearly separated from live paths unless the user explicitly asks to integrate them.

## Mockup Workflow

1. Define what is being mocked:
   - UI layout
   - API response
   - schema/table shape
   - dashboard panel
   - data pipeline fixture
   - simulation output
2. Define the non-goals:
   - no live service mutation
   - no production schema migration
   - no request-time expensive path
   - no permanent compatibility promise
3. Build the smallest useful prototype:
   - static fixture before live data
   - local-only route before deployed route
   - fake panel before backend materializer
   - one account/protocol before all protocols
4. Validate ergonomics and cost:
   - payload size estimate
   - chart/table density
   - browser memory risk
   - query or computation plan
   - missing fields and units
5. Convert to next artifact:
   - contract if shape is good
   - budget if cost is uncertain
   - implementation slice if both are stable

## Frontend Notes

- Reuse existing components before inventing new ones.
- Do not hide expensive backend requirements behind a pretty UI.
- Keep mocked data visibly replaceable by a real contract.
- For analytics pages, prefer Current + Selected History + Delta/Tail instead of full snapshots.

## Output Shape

1. Mockup scope and non-goals.
2. Prototype shape or fixture.
3. Visual/data behavior.
4. Cost and risk notes.
5. Fields or contracts needed for production.
6. Next slice.

If a mockup would accidentally become production behavior, stop and request an explicit implementation task.
