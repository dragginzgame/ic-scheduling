# ic-timers

Isolated async Once timers and synchronous prearmed watchdogs for Internet
Computer canisters. Scheduling runs in an installed Wasm canister. This crate
owns the global timer and must not be combined with another timer provider.

Both targets accept compatible Platform Runtime 0.23 patches from 0.23.21.
Native builds expose the same handle types and functions for callers that
type-check shared orchestration. Outside an installed canister, initialization,
binding and runtime diagnostics return `Error::Uninitialized`.
A host may select a supported patch without requiring Timers to name that exact
patch. Cargo must still resolve one Runtime and its matching executor guard.

Call `initialize`, bind a callback with an explicit `Lifetime`, and update demand
through its returned capability. Timestamps are unsigned Unix nanoseconds.
The provider admits 64 declarations, eight outstanding transport flights and
four submissions per control turn. Pressure defers delivery; a due time does
not guarantee punctual execution. Callbacks execute in isolated messages. Newer owner commands take precedence
over callback results. Abandoned Once work remains blocked until explicit owner
reconciliation; a timeout never authorizes replay of business effects.

`Lifetime::Retained` keeps the declaration until explicit removal.
`Lifetime::RemoveWhenStopped` releases it after a committed stop and definitive
settlement. Dropping a handle does not cancel work. Removal refuses running or
uncertain Once work and running/settling watchdog tickets.

## Once retry policy

Use `bind_once_with_retry` to select the policy at binding. The callback
returns an outcome and the owner sets the first deadline separately.

```rust,no_run
use ic_timers::{
    Lifetime, Once, OnceDemand, OnceRetryError, OnceRetryOutcome, OnceRetryPolicy,
    RetryBackoff, RetryJitter, bind_once_with_retry,
};
use std::{future::Future, num::NonZeroU32, time::Duration};

fn arm_publication<F, Fut>(first_at: u64, publish: F) -> Result<Once, OnceRetryError>
where
    F: FnMut() -> Fut + 'static,
    Fut: Future<Output = OnceRetryOutcome> + 'static,
{
    ic_timers::initialize()?;
    let timer = bind_once_with_retry(
        ["directory", "registry", "publish"],
        Lifetime::Retained,
        OnceRetryPolicy {
            backoff: RetryBackoff::Doubling {
                initial: Duration::from_secs(10 * 60),
                cap: Duration::from_secs(80 * 60),
            },
            jitter: RetryJitter::Off,
            max_attempts: NonZeroU32::new(6).unwrap(),
        },
        publish,
    )?;
    timer.set(OnceDemand::At(first_at))?;
    Ok(timer)
}
```

Six successive `RetrySafeFailure` returns wait 10, 20, 40, 80 and 80 minutes
after the first five completions. The sixth failure exhausts the sequence.
Use `RetryBackoff::Fixed { delay }` for the same delay after each failure.
Existing `bind_once` callbacks can still choose `OnceNext::After(delay)` directly.

Select `RetryJitter::Spread { window }` to shorten each wait by a deterministic
offset keyed by canister, timer identity and failed attempt. With a ten-minute
delay and a two-minute window, eligibility falls between eight and ten minutes
after completion. Jitter applies to either backoff, respects the cap, and
always leaves a positive wait. A zero window is equivalent to `Off`. Delivery
pressure may still delay execution past eligibility.

Return `RetrySafeFailure` only after establishing that repeating the effect is
safe. Metrics record it as a normal expected failure. `Success`, `NoWork`, and
`ExpectedFailure` end the sequence. A new owner
deadline starts a fresh sequence, even if it equals a pending retry's deadline.
An owner command during a callback supersedes its result. Traps require
explicit reconciliation, and ordinary recovery starts a fresh sequence.

On a retained timer, `retry_status()` reports `Exhausted` after budget or
deadline exhaustion. The timer stops, and the host decides when to start
a fresh sequence for pending business work. A remove-on-stop declaration
is released on settlement, so use `Lifetime::Retained` to observe exhaustion.

For upgrades, use `status()` to reject running or recovery-required work unless
the host has a separate reconciliation procedure. For an armed retry, persist
the `Pending` failure count and absolute deadline atomically with the matching
timer identity, policy, callback definition and business intent. Bind fresh
after upgrade and call `restore_retry(failed_attempts, at)` before setting any
demand. Restoration uses the saved deadline, including jitter, and a past
deadline is already eligible. Reconstruct an ordinary first deadline with
`set(OnceDemand::At(at))`.

The optional `metrics` feature adds aggregate counters and bounded sorted
declaration inventory using ic-metrics arithmetic. Diagnostics carry no control
authority. No calendar dependencies are included.
Hosts with a shared metrics store can pass an `Rc<MetricsStorage>` to
`initialize_with_metrics`. Timer events update that storage directly and both
the host and `metrics()` read the same counters. Install fresh storage on
upgrade. An initialized runtime cannot switch stores.

Hosts own durable intent, effect reconciliation and fresh-runtime reconstruction
on upgrade. Heap snapshots and exactly-once remote effects are not provided.
This is a breaking redesign of the 0.44 API; it has no compatibility facade.

See the [repository](https://github.com/dragginzgame/ic-scheduling) for design,
grouped changelogs and local installed-canister qualification evidence.
