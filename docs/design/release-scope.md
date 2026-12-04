# First-release scope: legacy capabilities plus accepted calendar work

Maintainer decision, 2026-11-15: retain capabilities present in legacy Timers/Jobs;
defer additional proposed capabilities. This supersedes earlier omission decisions
where they removed legacy behavior. It does not require old API names, a
compatibility facade, old storage formats or transplanting the old architecture.
Already accepted UTC cron, bounded catch-up and optional features remain in scope.

## Crates.io completion target

The initial rewrite shipped as Timers 0.45.9 and Jobs 0.37.9. The
[completed rollout record](https://github.com/dragginzgame/ic-scheduling/blob/55e637a812332aef538e41867066d4e0df3b63f2/docs/design/release-scope.md#cratesio-completion-target)
preserves the original scope, qualification gates and release exceptions.

Follow [release operations](../operations/releases.md) for ongoing native,
Wasm, installed lifecycle and resource checks, archive admission, and registry
verification. Publish Timers before Jobs when releasing the pair. Consumer
adoption and production budgets remain host-owned.

## Capability boundary

Evidence is the clean local legacy Scheduling checkout at
`0e5e09ed24e88d6d62a6d2dc923afbb53dc8619e`, especially Jobs' README, `policy.rs`,
`job.rs` and Timers' public exports. This is source evidence, not deployment proof.

| Capability | Release disposition |
| --- | --- |
| Retained Once and pre-armed watchdog execution | Implemented; preserve failure/ownership guarantees |
| Five-field UTC cron | Accepted new requirement; implemented through Saffron |
| Latest-due coalescing for Jobs | Not in legacy Jobs; defer. Watchdog tick coalescing remains implemented |
| Fixed-rate elapsed intervals | Implemented through `Schedule::fixed_rate` |
| One-shot Jobs | `Schedule::once` implemented in 0.37.7 using shared admission, delivery policy and recovery |
| Jobs recurrence after completion | `Schedule::after_completion` added in 0.37.8; shared cursor preserves completion-relative deadlines |
| Bounded retries/backoff with stable effect identity | 0.37.9 integrates explicit retry-safe outcomes and pending retry checkpoints; unresolved records now reconstruct blocked with exact attempt identity |
| Persisted Running/Uncertain records and explicit disposition | Explicit unresolved export/restore and Retire/RetrySafe dispositions implemented; installed running/trapped upgrades pass |
| Pause/resume, reschedule and pending cancellation | Implemented; 0.37.8 adds terminal cancellation with checkpoint reconstruction and unsettled-work refusal |
| Durable attempt correlation and recorded outcomes | Attempt identifies revision, scheduled time and attempt number. Checkpoint v1 retains the latest normal result or recovery disposition. |
| Completion-relative timer recurrence | `OnceNext::After` added in 0.45.7 through the existing Once provider; no separate registration family |
| Once business retry policy | Opt-in fixed delay, capped doubling and bounded jitter for explicit retry-safe returns. Hosts own pending intent and upgrade persistence. [Scheduling #9](https://github.com/dragginzgame/ic-scheduling/issues/9) |
| Legacy transient timers and explicit removal | Implemented with checked incarnations, unsettled-work refusal and installed capture-lifetime checks |
| Legacy inventory/failure diagnostics | Bounded sorted inventory and declaration failure observations implemented behind metrics, without control authority |
| Named zones, seconds cron, holiday calendars, parallel runs per job | Additional proposals, not legacy requirements; defer |

See the [Jobs design](jobs.md) for deadline, catch-up, cancellation, and
[checkpoint v1](jobs.md#persistence-and-composition-gate) semantics.
