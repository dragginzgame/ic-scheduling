# IC Scheduling

Use [`ic-timers`](crates/ic-timers/README.md) when a canister owns a deadline and needs a callback. Use [`ic-jobs`](crates/ic-jobs/README.md) when the application owns a schedule and needs to decide which occurrence to run, skip, retry, or restore after upgrade.

| I need to… | Start with |
| --- | --- |
| Wake a canister at a deadline and run async work | Timers Once |
| Keep a successor wakeup armed while a synchronous callback runs | Timers watchdog |
| Calculate the next UTC cron or fixed-rate occurrence | Jobs with `calendar` |
| Execute occurrences with a lateness policy and checkpoint progress | Jobs with `execution`, which includes `calendar` and uses Timers Once |

## Arm a timer

Add `ic-timers` to the canister with `cargo add ic-timers`. Call this function once during canister initialization, passing a deadline in Unix nanoseconds. The callback runs in an isolated message once it is eligible. The timer provider owns the canister’s global timer.

```rust
use ic_timers::{Error, Lifetime, Observation, Once, OnceDemand, OnceNext, OnceResult};

fn arm_reminder(deadline_ns: u64) -> Result<Once, Error> {
    ic_timers::initialize()?;
    let timer = ic_timers::bind_once(
        ["app", "reminders", "notify"],
        Lifetime::RemoveWhenStopped,
        || async {
            // Perform the application's reminder work here.
            OnceResult { observation: Observation::Success, next: OnceNext::Stop }
        },
    )?;
    timer.set(OnceDemand::At(deadline_ns))?;
    Ok(timer)
}
```

The returned handle lets the owner change demand. Dropping it leaves the timer armed. With this lifetime, the declaration is released after the callback stops and settles. See [Once and watchdog behavior](docs/design/DESIGN.md#5-once-state-and-uncertainty) and the [timer retry example](crates/ic-timers/README.md#once-retry-policy).

## Preview a job schedule

Add `ic-jobs` with `cargo add ic-jobs --features calendar`. This example runs on a host without a canister or simulator. It finds the first 09:00 UTC occurrence in the first day after the Unix epoch.

```rust
use ic_jobs::Schedule;

let hour_ns = 3_600_000_000_000_u64;
let daily = Schedule::parse("0 9 * * *").unwrap();
assert_eq!(daily.next_after(0, 24 * hour_ns), Some(9 * hour_ns));
```

Calendar expressions have five fields and minute precision. For installed execution, enable `execution` and choose whether late occurrences are skipped or processed in a bounded catch-up batch. See the [calendar contract](docs/design/jobs.md#scheduling-contract) and [lateness and failure policies](docs/design/jobs.md#late-execution-overlap-and-failure).

## Upgrades and uncertain work

The host owns durable intent and reconstructs bindings after upgrade. Persist Jobs checkpoints atomically with the corresponding application state. An unresolved attempt restores blocked. Before retrying a callback that may already have produced an effect, the host must reconcile the outcome and explicitly establish that repeating it is safe. [Timer lifecycle](docs/design/DESIGN.md#8-lifecycle-and-observation) · [Job checkpoints](docs/design/jobs.md#persistence-and-composition-gate) · [Unresolved job recovery](docs/design/jobs.md#explicit-unresolved-reconstruction)

## Development

Prepare the [pinned Rust toolchain](rust-toolchain.toml), then run these commands from the repository root:

```sh
make install-tools
make tools-check
make install-hooks
make check
```

For focused checks, use `make lint PACKAGE=ic-timers` or `cargo test --locked -p ic-jobs --features calendar --lib`. The [qualification guide](qualification/README.md) covers installed PocketIC checks. Each crate has its own [release changelog](CHANGELOG.md). See [release operations](docs/operations/releases.md) for publication.
