# Installed Once provider

See the [qualification guide](../../qualification/README.md) for current commands.

## Implemented boundary

On wasm32, initialize is idempotent for the live heap. bind_once retains a
non-Send callback factory under bounded owner/group/name components. Once exposes
set, status and recover. Native builds expose common types and test the private
state/binding layers, without offering a fake platform scheduler.

Global-timer control reserves bounded flight records before sending self-calls.
No consumer callback runs in that message. Dispatch authenticates self-caller
before decoding exactly 16 bytes: initialization canister version and checked
flight sequence, both little-endian u64. Pending flight lookup supplies declaration
and ticket authority; incoming bytes cannot directly choose a callback slot.
A normal upgrade changes the initialization version; the stale-message fence
is implemented but upgrade delivery remains unqualified. Snapshot restore remains
unsupported. Handles and closures are volatile and must be rebound by the host.

Factory acceptance precedes user code, outside table/flight borrows. Initial
factory traps roll back the work message; the earlier flight record remains and
its rejection blocks the still-current ticket for explicit recovery without
calling the factory again. Post-await runtime cleanup abandons the accepted
attempt. Ordinary rearming is refused until owner reconciliation supplies the
current recovery token. A rejection alone never retires a still-Running future:
that situation faults the provider. Unexpected task cancellation also faults it.

Submission refusal/preflight insufficiency preserves eligibility and backs off;
it is not treated as accepted work. This path is implemented but not yet fault-
injection qualified. Public control errors distinguish validation/recovery errors
from terminal provider faults; the latter stop further dispatch and report Faulted.
Owner commands and callback successors remain separate from business effects.

Provisional, unmeasured bounds: 64 retained declarations, 8 simultaneous flights,
4 submissions per control turn, 1-second pressure/refusal retry. A rotating scan
and duplicate-flight suppression avoid a second scheduling queue. These numbers
are not advertised production capacity or latency guarantees.

Cargo links identity is ic-timers-global-timer (matching the old provider's
singleton identity), preventing co-linking incompatible versions. The installed
Wasm was inspected for exactly one canister_global_timer and the expected
canister_update __ic_scheduling_once export. Previous platform timer values are
checked against the provider's observation; foreign writes fault the provider.
This detection does not prove exclusive ownership against arbitrary host code.

## Installed outcomes

Five fixture scenarios passed:

1. At(0) does not execute inline; isolated work awaits a real echo call and stops.
2. Initial factory trap leaves RecoveryRequired, with no committed callback start.
3. Post-await trap leaves RecoveryRequired, with a committed start but no finish.
4. During the await, repeated owner Inactive defeats callback At(0).
5. During the await, repeated owner At(0) defeats callback Stop and produces one
   later attempt after settlement, not overlapping work.

Both abandonment scenarios refuse ordinary rearm, accept explicit recovery to
Inactive, and subsequently complete a freshly armed attempt. External dispatch
calls are rejected. Native core/binding tests (10) pass. Native/Wasm Clippy,
Wasm Rustdoc, fixture/driver Clippy and formatting checks pass.

Reproduce installed checks using a separately prepared server:

```sh
make check-once POCKET_IC_BIN=/absolute/path/to/pocket-ic
```

The server needs local loopback access. No check downloads a server. Run native
checks with cargo test -p ic-timers --lib --locked --offline; use
cargo clippy -p ic-timers --target wasm32-unknown-unknown --locked --offline -- -D warnings
for the actual provider. The platform API is wasm32-only, so native documentation
alone does not cover it.

Compiler: Rust 1.100.0 (0ef1bc386 2026-11-09). Platform Runtime =0.22.5,
PocketIC client/server 16.0.0. Product and qualification locks select thiserror
2.0.18 for the same tested runtime graph; PocketIC 16.0.0 requires that exact
version. No direct thiserror dependency was added to product code.

Recorded tested Wasm (before subsequent documentation-only edits):
905859887700493cff6aa2773bc2fd5eba262413066e7976f4182d1f818bc80f.
Product lock: 173b63045f39ff598c4c454f7806fde0114da3e45108a39d51f9d194a949d054.
Qualification lock: 89cc6423f8aefb118d36fdb0eee2f51605d7a10f330460f245d293374514eb93.
Server identity is recorded in the [executor prerequisite](executor-probe.md).

## Once delivery after asynchronous refusal

A private Once self-call can be submitted successfully and later rejected by the
replica before the callback commits acceptance. For a current reservation, the
provider recognizes reject code 2 with the diagnostic token `IC0207` and code 5
with `IC0508` or `IC0509`. These tokens depend on replica message formatting.
Other non-reply outcomes retain the existing trap and uncertain-work handling.

Recognized refusals count as a deferral. The declaration retains its original
deadline and becomes eligible for a fresh delivery ticket after 60 seconds.
Cancellation or a new deadline supersedes the reservation. Repeated reconciliation
of the same deadline preserves the delay. A delivery deferral precedes any Jobs
callback and consumes no occurrence attempt or business retry budget.

## Opt-in Once retry policy — 2026-12-02

[Scheduling #9](https://github.com/dragginzgame/ic-scheduling/issues/9) selects
fixed delay or capped doubling at binding, with optional deterministic spread.
The provider commits the count and next deadline only when a matching accepted
callback settles with an explicit retry-safe result and the owner has supplied
no newer demand. For a policy timer with a pending retry, setting the same
deadline explicitly replaces the retry with the first attempt of a fresh
sequence.

On local PocketIC 16.0.0, `make check-once` observed waits of 10, 20, 40,
80 and 80 seconds followed by exhaustion at six attempts. It upgraded with an
armed retry and verified that the saved deadline and count survived, the timer
waited until due, and the following wait continued doubling. Fixed delay and
bounded spread passed alongside owner reset, terminal results and trap
reconciliation. Native tests cover invalid policy and restore inputs, stale
tickets, owner precedence, delay overflow and a bounded spread across canister
identities. The paired metrics suite and Timers and Jobs regressions passed.
