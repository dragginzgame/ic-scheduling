# Installed Once provider

See the [qualification guide](../../qualification/README.md) for current commands.

## Installed behavior

The provider uses the [public timer contract](../design/DESIGN.md#4-public-contract),
[Once recovery transitions](../design/DESIGN.md#5-once-state-and-uncertainty)
and [authenticated transport](../design/DESIGN.md#7-message-boundaries-and-transport).
The installed suite exercises callback isolation, stale dispatch rejection,
owner precedence, initial and post-await traps, held-flight pressure,
low-cycle submission deferral, and fresh-runtime deadline reconstruction.

Run `make check-once POCKET_IC_BIN=/absolute/path/to/pocket-ic` with the
prepared server and local loopback access. The
[qualification guide](../../qualification/README.md) lists focused scenarios
and their limits. Installed results are local observations.

The [original Once qualification record](https://github.com/dragginzgame/ic-scheduling/blob/55e637a812332aef538e41867066d4e0df3b63f2/docs/evidence/once-provider.md#implemented-boundary)
retains the first provider slice, its compiler and dependency selections,
and the tested Wasm digest.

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
