---
name: rpc-router
description: Understand, inspect, change or operate RLD-Labs/rpc-router, the standalone Rust RPC acquisition service for Aave, Spark, Compound, Morpho, Fluid and Euler. Use for its routing, head quorum, provider pauses, metrics, configuration, release, consumer verification or router-only rollback. Generic RPC protocol questions do not require this skill; use anchor-rpc-witness for same-block indexed-data comparisons.
---

# RPC router

## Owner and authority

Use the reviewed revision of `RLD-Labs/rpc-router` for the requested task.
Read its applicable AGENTS.md and `.agents/skills/rpc-router/SKILL.md` before
using version-specific instructions. Resolve paths from that checkout. If the
owner guidance is unavailable or conflicts with the target release, report the
gap and hold dependent actions. Never infer the deployed version from main,
an installed skill, or this guide.

Default to read-only. Source changes, publication, deployment, restart,
credential changes, consumer cutover and rollback each require their own
authority. Keep runtime ownership outside task worktrees. Never print secrets
or copy private configuration into the package.

## Verification

- Identify the target chain, release artifact, owner runbook and consumer.
  Derive endpoints, quorum rules, budgets and recovery procedures from that
  release and authorized observations. Keep historical and active evidence apart.
- Trace a request through admission, provider selection and response validation.
  Check head progress, disagreements, provider pauses and unavailable results
  against the owner contract. Report missing evidence explicitly.
- Check affected consumers at a common block number and hash with independent
  evidence. Verify progress and error handling separately from service health.
- Before an authorized release or rollback, verify the owner's required checks,
  previous artifact, configuration and recovery state. Keep consumer data and
  checkpoints under their own owners. Verify service and consumer behavior again
  after the action.
