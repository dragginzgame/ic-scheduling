# Timers changelog

## [0.46.25] - Unreleased

### 📚 Documentation

- Keep current design and qualification guidance in the maintained guides and
  link completed rollout and test evidence at their recorded revisions.

### 🛠️ Development

- Adopt Toko Tooling 0.47.7 and require the selected release version to match
  its prepared changelog entry.
- Retain the shipped Entropy fixture's dependency graph. Review its Wire and
  Logging selections at the next Entropy qualification repin.

## [0.46.24] - 2026-12-03

### 📚 Documentation

- Lead with a Once timer quick start and link historical qualification evidence
  at its recorded revision.

### 🛠️ Development

- Lock Metrics 0.30.28 in both workspaces. Review Wire 0.34.8 and Logging 0.26.5
  at the next Entropy qualification repin.

## [0.46.23] - 2026-12-03

### 🛠️ Development

- Adopt Toko Tooling 0.47.5. The installed LOC reporter can rank tracked
  Markdown, and publication verification hooks receive the selected mode and
  evidence paths.
- Lock Metrics 0.30.27 in both workspaces and Testkit 0.111.1 in qualification.
- Review Wire 0.34.8 and Logging 0.26.4 at the next Entropy qualification repin.

## [0.46.22] - 2026-12-03

### 📚 Documentation

- Route provider work to the applicable Once, watchdog, transport and lifecycle guidance.
  [#10 — Separate the Timers and Jobs agent reading paths](https://github.com/dragginzgame/ic-scheduling/issues/10)

### 🛠️ Development

- Defer Toko Tooling 0.47.3, Testkit 0.111.1, and Metrics 0.30.27 to the next
  dependency maintenance pass. Review Wire 0.34.6 and Logging 0.26.4 when
  repinning the Entropy qualification revision.

## [0.46.21] - 2026-12-02

### ✨ Added

- Declare fixed-delay or capped-doubling retries on a Once timer with
  `bind_once_with_retry`. Optional bounded jitter works with either rule.
  Callbacks opt in to a retry by returning `RetrySafeFailure`. Hosts can observe
  exhaustion and restore a pending retry's deadline and consumed attempt count.
  [Scheduling #9](https://github.com/dragginzgame/ic-scheduling/issues/9)

## [0.46.20] - 2026-12-02

### 🛠️ Development

- Adopt Toko Tooling 0.47.2 and its release qualification review.
- Run the released Entropy 0.7.3 buffered lifecycle against candidate Timers
  without the historical migration patch.
  [Scheduling #8](https://github.com/dragginzgame/ic-scheduling/issues/8)
- Lock Platform Runtime and guard 0.23.31 and Metrics 0.30.26 in both
  Scheduling workspaces. Qualification locks Protocol 0.3.12. The pinned
  Entropy release supplies its own reviewed dependency graph.

## [0.46.19] - 2026-11-29

### 🛠️ Development

- Select IC Platform Runtime and its matching guard 0.23.29 in both
  workspaces. Qualify the same Runtime with Testkit 0.110.7 in the installed
  probes and Entropy integration.
- Adopt Toko Tooling 0.47.0 in both workspaces and the Entropy fixture.
  Its tool catalog pins ICP CLI 1.9.0 and supports Linux x86-64 and Apple
  Silicon for ICP CLI workflows.

## [0.46.18] - 2026-11-26

### 🛠️ Development

- Select Platform Types 0.21.6 in the product lock. Its bounded Base32 codec
  removes the transitive `data-encoding` dependency from the product workspace.
- Adopt Toko Tooling 0.46.8 in both workspaces.

## [0.46.17] - 2026-11-26

### 🛠️ Development

- Adopt Toko Tooling 0.46.5. `make deps-list` lists product versions and release
  groups by default. Add `DEPENDENCY_MANIFEST=qualification/Cargo.toml` to include probes and drivers.

## [0.46.16] - 2026-11-26

### 🐛 Fixed

- Fix a Once timer getting stuck in `RecoveryRequired` after its self-call was
  submitted but the replica rejected execution before callback acceptance
  committed. Previously, topping up cycles or restarting the canister left the
  timer waiting for manual recovery. The provider now recognizes insufficient
  execution cycles (reject code 2 with `IC0207`) and a stopped or stopping
  canister (reject code 5 with `IC0508` or `IC0509`). Callback traps and
  ambiguous rejections still follow the explicit recovery path.
- Keep the affected declaration armed at its original deadline. It becomes
  eligible for a fresh delivery ticket after 60 seconds. Other timers can run
  during that delay. Cancelling or rescheduling through the original handle
  supersedes the pending delivery, and a late response for an obsolete ticket
  cannot defer its replacement.
- With metrics enabled, a recognized rejection counts as a deferred delivery.
  For `ic-jobs` users, the deferral happens before the job callback starts and
  consumes no occurrence attempt or business retry budget.

Motoko reported the related top-up failure in
[Motoko #6438 — Timers can remain inactive after a frozen canister is topped up](https://github.com/caffeinelabs/motoko/issues/6438).
Its fixes cover [low-cycle timer dispatch (#6440)](https://github.com/caffeinelabs/motoko/pull/6440)
and [cancelling a pending retry by its original timer ID (#6449)](https://github.com/caffeinelabs/motoko/pull/6449).

## [0.46.15] - 2026-11-25

### 🛠️ Development

- Update the workspace locks to Platform Runtime and its guard 0.23.27 and Platform Types 0.21.5.

## [0.46.14] - 2026-11-24

### 🛠️ Development

- Adopt Toko Tooling 0.46.3 and select Platform Runtime 0.23.25 in both workspace locks.
  The installed scheduler and Entropy lifecycle checks use Testkit 0.110.4.

## [0.46.13] - 2026-11-20

### ➕ Added

- Allow canister hosts to supply aggregate metrics storage at timer initialization.
  Timer events update that storage directly, and diagnostics read the same counters.

### 🛠️ Development

- Adopt Toko Tooling 0.46.0 and qualify caller-selected Cargo network mode.
- Select Metrics 0.30.20 in both workspace locks.

## [0.46.12] - 2026-11-20

### 🔧 Changed

- Require Platform Runtime 0.23.21 or a compatible later 0.23 patch on both targets.
- Use Platform Runtime directly for clock reads after timer admission.

### 🛠️ Development

- Select Platform Runtime and guard 0.23.23, Types 0.21.4 and Metrics 0.30.19
  in both locks, plus Testkit 0.110.3 in qualification.
- Cover rejection and stale dispatch authority in native tests. Adopt Toko
  Tooling 0.45.22 and run its Cargo workspace lint audit.

## [0.46.11] - 2026-11-19

### 📝 Summary

- Select Platform Runtime and guard 0.23.22 in both workspace locks and
  Protocol 0.3.7 in qualification.
- Adopt Toko Tooling 0.45.21 and align return spacing and canister entrypoint headers.

## [0.46.10] - 2026-11-19

### 🔧 Changed

- Expose the timer handles, operations and metrics to native type-checking.
  Native calls requiring a live timer runtime refuse before admitting work. [#5](https://github.com/dragginzgame/ic-scheduling/issues/5)
- Select Metrics 0.30.17 and Platform Runtime and guard 0.23.20 in development
  and qualification.

## [0.46.9] - 2026-11-19

### 🧹 Cleanup

- Adopt Toko Tooling 0.45.16 and consolidate metrics feature conditions on re-exports.

## [0.46.8] - 2026-11-19

### 🧹 Cleanup

- Group the `inventory` and `metrics` re-exports under their shared Wasm feature condition.

## [0.46.7] - 2026-11-19

### 🛠️ Development

- Adopt Toko Tooling 0.45.3 and qualify exact-stage reuse and batch timing summaries.
- Adopt Toko Tooling 0.45.13, honor invocation-scoped Cargo offline settings and
  align Rust module layout with the engineering baseline.

## [0.46.6] - 2026-11-18

### 🛠️ Development

- Centralize the metadata-editor selection used by CI, release and qualification;
  verify that offline admission rejects a mismatched selection.

## [0.46.5] - 2026-11-17

### 🛠️ Development

- Adopt Testkit 0.110.0 and Toko Tooling 0.45.0, including the maintained Entropy fixture.
- Move metrics tests into ordinary module files without changing behavior.

## [0.46.4] - 2026-11-17

### 🛠️ Development

- Adopt Testkit 0.109.0 in native qualification and the pinned Entropy fixture.
- Bind qualification receipts to release intent and invalidate previous success
  before retries, preserving full Timers reverse-consumer qualification.
- Reuse the exact final-candidate Rust stage across release groups on qualified
  Linux hosts; reject missing or changed original evidence before preparation.
- Keep Timers reverse-consumer archive qualification while narrowing Jobs-only
  final archive admission. This addresses the archive dispatch portion of
  [deployment validation #4](https://github.com/dragginzgame/ic-scheduling/issues/4).
- Reuse Toko's pinned CI installer for Gitleaks and its nonempty Cargo test
  runner for native and Entropy qualification.
- Let the CI diagnostic-size fixture drain its piped output before exit, fixing
  the macOS truncation rehearsal without changing the published library.

## [0.46.3] - 2026-11-17

### 🛠️ Development

- Adopt published Runtime/guard 0.23.16 and Metrics 0.30.9. Move native and
  pinned Entropy qualification to Testkit 0.108.0 / Protocol 0.3.4, completing
  the held-reply migration to Protocol 0.3 without changing the library API.
- Bound native and scanner CI jobs using measured timings, with earlier command
  deadlines that retain sanitized failure evidence before the hard job limit.
- Accept compatible Runtime 0.23 patches from 0.23.14 instead of requiring one
  exact patch, allowing hosts to select 0.23.14 or 0.23.15 with one matching
  executor guard. Composition also covers the selected Runtime 0.23.16.
  Resolves [Scheduling #3 — Qualify Timers with Platform Runtime 0.23.15](https://github.com/dragginzgame/ic-scheduling/issues/3).

## [0.46.2] - 2026-11-17

### 🛠️ Development

- Allow compatible Metrics 0.30 patch updates from 0.30.8 instead of requiring
  that exact patch. The current locked selection remains 0.30.8.

## [0.46.1] - 2026-11-17

### 🛠️ Development

- Adopt Runtime 0.23.15 across products and independent qualification with one
  executor and guard.
- Refresh native fixtures to Testkit 0.107.4 / Protocol 0.2.8, using the compatible
  requirement supplied by [Tooling #9 — Admit published Protocol 0.2.7 in Testkit's held-reply fixtures](https://github.com/dragginzgame/ic-tooling/issues/9).
- Move direct Entropy qualification to Protocol 0.3.2 and Wire's explicit frame
  codec API; the native held-reply supplier retains its supported 0.2 range.
- Use the published standalone metadata renderer for release preparation and
  native CI, resolving [Tooling #8 — Supply a released successor for the displaced Cargo release metadata editor](https://github.com/dragginzgame/ic-tooling/issues/8).

## [0.46.0] - 2026-11-16

### 💥 Changed

- Move the execution provider to the Runtime 0.23 cohort. Canisters composing
  Timers with Runtime 0.22 must migrate their runtime callers together; two
  executor guards remain refused. Tracks
  [Scheduling #2 — Migrate Timers to Runtime 0.23 with one executor and retained watchdog recovery](https://github.com/dragginzgame/ic-scheduling/issues/2).
- Use timer/update roots and committed task observations for abandonment custody;
  failed cleanup remains blocked. Honor immediate submission backoff before
  attempting another flight in the same control turn.

### 🛠️ Development

- Migrate native and Wasm qualification to Types 0.21.2, Protocol 0.2.6 and
  Testkit 0.107.2, retaining the installed failure and upgrade coverage.
- Retain bounded, sanitized CI setup failure diagnostics and selected hidden
  Rust attempt logs as seven-day artifacts, preserving the failing status.
- Adopt Toko Tooling 0.44.11, including flat qualification layout, independent
  dependency selection and repository-wide named-supplier adoption guidance.

## [0.45.12] - 2026-11-16

### 🛠️ Development

- Adopt Toko Tooling 0.44.6 and qualify installed behavior with Testkit 0.107.1.
- Migrate held-flight and upgrade probes to Testkit's admitted catalog API,
  preserving their explicit resource limits and caller-owned simulator progress.
- Read the pinned Entropy integration commit independently of its working tree,
  preserving immutable source admission while allowing concurrent consumer work.
- Retain Runtime 0.22.5: released 0.23.11 lacks the timer, incarnation and
  trap-aware executor primitives required by the provider. Revisit migration
  when Platform supplies those capabilities; no replacement runtime is embedded here.

## [0.45.11] - 2026-11-16

### 🛠️ Development

- Adopt Toko Tooling 0.44.5 and activate the canonical staged-formatting hook,
  with focused qualification across product and qualification workspaces.
  Fixes [#1](https://github.com/dragginzgame/ic-scheduling/issues/1).

## [0.45.10] - 2026-11-15

### 🛠️ Development

- Place modules with child files under their own `mod.rs`, preserving public paths.

- Use public timer commands directly in the engines, removing duplicate enums
  and conversions without changing the public API.

## [0.45.9] - 2026-11-15

### ✨ Added

- Require an explicit retained or remove-on-stop lifetime at binding. Add safe
  removal, reusable bounded slots and checked declaration incarnations so stale
  handles and queued deliveries cannot control replacements.
- Keep running or uncertain Once work and unsettled watchdog tickets allocated.
  Release detached callback captures outside internal borrows; qualify reentrant
  destruction and cleanup traps in installed canisters.
- Extend optional metrics with bounded, sorted declaration inventory and per-timer
  acceptance, completion, abandonment and expected-failure observations. Inventory
  carries no control or recovery authority and uses ic-metrics arithmetic.

## [0.45.8] - Development checkpoint

GitHub-only version checkpoint; no Timers behavior changes in this iteration.
Not a crates.io release; qualification gates remain open.

## [0.45.7] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Qualification gates remain open.

### ✨ Added

- Add `OnceNext::After` for completion-relative recurrence through the existing
  retained Once provider. Require a positive delay; stop on timestamp overflow.
  Preserve newer owner commands and explicit recovery after abandonment.

## [0.45.6] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Qualification gates remain open.

### ♻️ Refactored

- Remove the test-only watchdog scan and Once-only selection mode. Native tests
  now use the production rotating selector, with only kind-checking helpers.
  Remove 16 net Rust lines across implementation and tests.
- Borrow the fixed 16-byte dispatch envelope from an array instead of allocating
  and growing a Vec. Preserve the authenticated incarnation/sequence wire format
  and let the protected async frame own the bytes through call settlement.
- Store callback trait objects directly in Rc/RefCell, removing the inner Box
  for Once factories and watchdog callbacks. Shared lifetime, exclusive invocation
  and rejected-capture drop ordering are unchanged; per-attempt futures stay pinned.

## [0.45.5] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Qualification gates remain open.

### ⚡ Performance

- Select Once and watchdog wakes in one table pass over existing flight records,
  removing two temporary vectors and 22 net product lines. Installed control
  measurements improve at 3 and 64 declarations; binding costs increase slightly.
  Record both outcomes and artifact sizes in the control-cost evidence.

### ♻️ Refactored

- Simplify declaration admission with borrowed identity checks and ordinary
  parameter/local drop ordering. Remove the private identity wrapper and callback
  Option/take bookkeeping; rejected identities no longer allocate owned strings.
  Preserve reentrant callback destruction outside the table borrow. Successful
  binding costs rise slightly in the measured fixture; document the trade-off.

### 🛠️ Development

- Adopt Toko Tooling 0.44.4 in both workspace locks and the official snapshot.
  Verify all eight package directories match Cargo names; executable tools and
  product suppliers are unchanged.

### 🧪 Testing

- Extend full-table capture qualification to rejected watchdog bindings and
  verify dropping all public handles preserves captures, identities and occupied
  declaration slots. Armed Once/watchdog work still executes and settles after
  every handle is dropped, with no recurrence after Stop. No provider
  implementation change was required.

## [0.45.4] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Qualification gates remain open.

### 🧪 Testing

- Qualify capture retention at the full mixed 64-declaration limit with maximum
  identity lengths, 30,720 control commands, reentrant rejected-capture destruction
  and three complete async/synchronous execution batches; record memory observations.
- Qualify a pinned Entropy migration in an isolated copy: native buffered and
  fresh-only checks, Wasm compilation and its existing installed refill/lifecycle
  journey. Retain a reviewable adapter patch; actual consumer adoption remains open.
- Add paired metrics-disabled/enabled Wasm qualification with identical work and
  exports, three fresh canisters per build, verified outcomes and measured setup
  and per-message instruction prefixes. Record fixture-inclusive binary costs.

## [0.45.3] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Qualification gates remain open.

### ✨ Added

- Add opt-in aggregate metrics backed by ic-metrics 0.30.8 counters: committed
  logical acceptance, normal return, abandonment, expected failure, refused
  submission and terminal provider fault. Overflow saturates with a sticky flag;
  recording has no scheduling authority or exporter callbacks.

### 🧪 Testing

- Check initial/post-await Once traps, watchdog rejection, low-cycle deferral,
  ordinary outcomes, reentrant reads, initialization preservation and upgrade
  reset. Native coverage verifies overflow remains diagnostic.

## [0.45.2] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Qualification gates remain open.

### 🧪 Testing

- Sample dispatch/resume message prefixes at 1, 8 and 64 declarations. Add
  independent cold/warm executor baselines, isolating a large runtime-entry
  component without claiming complete callback or settlement costs.

- Measure synchronous owner operations at three and 64 declarations in installed
  Wasm, with three fresh-canister samples per case and explicit counter overhead.
  Record the observed costs without claiming async lifetime or full-flight costs.

- Verify a short watchdog cadence cannot bypass low-cycle delivery backoff after
  funding is restored; cadence advances before one eventual callback completion.

- Hold all eight shared flights while watchdog cadence advances; releasing one
  flight admits one coalesced callback without replaying missed opportunities.

- Exercise consumer-owned async admission from synchronous watchdogs: eleven
  admission callbacks leave exactly one held physical request, while watchdog
  transport settles independently. Releasing the request completes it once.

## [0.45.1] - Development checkpoint

GitHub-only checkpoint; not a crates.io release. Remaining qualification gates
continue to block publication.

### ✨ Added

- Connect watchdogs to the shared IC timer, bounded flights and authenticated
  dispatch. Add synchronous binding, demand and status APIs; preserve cadence
  advancement independently of delivery pressure and retain tickets until settlement.

- Add the private watchdog state core: cadence advancement, coalesced work tickets,
  owner precedence, settlement custody and checked exhaustion.
- Retain private synchronous watchdog callbacks in the same bounded declaration
  table as Once, with shared identity admission and callback execution outside
  table borrows.

- Add the initial wasm32 Once provider: idempotent initialization, retained
  binding, explicit owner control/status/recovery and isolated async execution.
- Bound self-call flights and per-turn submission, authenticate dispatch, fence
  upgrade-era messages, back off submission pressure and detect timer interference.
  Retain flight evidence so initial and post-await traps cannot silently replay work.
- Add the Cargo global-timer singleton guard. Watchdog pressure qualification and
  metrics remain unfinished.

### 🐛 Fixed

- Exclude already-submitted tickets from the next deadline calculation. Pending
  work no longer adds a one-second delay to unrelated due declarations while
  flight capacity is available; full capacity and submission refusal still back off.

### 🧪 Testing

- Hold a live Once attempt through a refused host upgrade, verify duplicate
  dispatch is inert and the original reply settles once, then upgrade with fresh
  armed demand. Unresolved-work upgrade reconciliation remains unqualified.

- Exercise real low-cycle submission refusal: retain armed work without acceptance,
  back off repeatedly, and complete once after funding and the retry deadline.

- Verify that a consumer destructor trapping during cleanup leaves a terminal
  fault with no replay. Exercise malformed/stale self-dispatch and host-owned
  reconstruction of an armed future deadline across an actual upgrade.

- Exercise all 64 declarations and the eight-flight limit using Testkit-held
  replies. Check cancellation, repeated demand without overlap, reverse-order
  settlement, later rearming, and visible faults on foreign global-timer writes.

- Route installed drivers through `ic-testkit::pocket_ic`, following ic-platform’s
  qualification boundary; remove direct PocketIC dependency selection.

- Add actual-provider PocketIC scenarios for completion, initial/post-await traps,
  explicit recovery and owner-command precedence across an await. Run with
  `make check-once`; resource measurements and remaining lifecycle/failure gates
  still block release.

Crates.io publication remains disabled.

## [0.45.0] - Development checkpoint

Recorded in local checkpoint commit 776a076. Not a crates.io release.

Development target for the breaking rewrite after published `ic-timers 0.44.3`
(crates.io index checked 2026-11-15). The private Once state core is implemented;
retained bindings are private and tested. Public initialization and IC execution
remain unimplemented/unqualified. Publication is disabled.

### ✨ Added

- Implement private Once eligibility and attempt custody with owner-command
  precedence, stale-ticket rejection, explicit recovery and checked counters.
  No dispatch API or timer provider is exposed yet.

- Add private retained callback bindings, bounded identity/table admission,
  runtime/declaration-scoped authority and rotating due selection. Callback
  invocation, polling and destruction occur outside table borrows.

### 🧪 Testing

- Add an independent installed executor probe using Platform Runtime 0.22.5 and
  PocketIC 16.0.0. Verify isolated async completion, initial/post-await traps and
  self-only admission. Reproduce with `make check-executor`; provider integration
  and cleanup-failure gates remain open.

- Cover no-overlap eligibility, command precedence, cancellation/replacement,
  stale completion/recovery, abandonment and counter exhaustion natively.
- Verify retained captures, reentrant consumer code/destructors, stale and
  cross-declaration authority, and capacity admission.
- Check native lint/docs and Wasm compilation; installed IC gates remain open.

### 🛠️ Development

- Establish an unpublished Timers crate scaffold on Rust 1.100.0 and reserve
  a separate qualification location for installed probes.
- Adopt Toko Tooling 0.44.3 with shared setup, formatting and dependency commands,
  including `make deps-list` and `make deps-update`.
