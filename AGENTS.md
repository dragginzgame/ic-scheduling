# IC Scheduling

Follow the installed [Toko Tooling baseline](TOKO-TOOLING.md) and this local overlay.
Use the [capability boundary](docs/design/release-scope.md#capability-boundary)
when deciding scope. Preserve legacy capabilities without transplanting the old
architecture, test suite or release machinery. Additional proposals require
maintainer direction. Relay is excluded. Other repositories are read-only
unless the maintainer separately authorizes edits.

## Reading paths

Before implementation, follow the paths that apply to the change.

- **Timers.** Read the [public contract](docs/design/DESIGN.md#4-public-contract)
  and the affected design sections for [Once](docs/design/DESIGN.md#5-once-state-and-uncertainty),
  [watchdogs](docs/design/DESIGN.md#6-watchdog-state-and-backlog),
  [transport](docs/design/DESIGN.md#7-message-boundaries-and-transport), or
  [lifecycle and observation](docs/design/DESIGN.md#8-lifecycle-and-observation).
  Use the [Once evidence](docs/evidence/once-provider.md),
  [watchdog evidence](docs/evidence/watchdog-state.md), and
  [qualification guide](qualification/README.md) for the affected checks and limits.
- **Jobs.** Read the relevant [scheduling contract](docs/design/jobs.md#scheduling-contract)
  and [late execution, overlap and failure](docs/design/jobs.md#late-execution-overlap-and-failure)
  sections. For checkpoints or recovery, read the [persistence contract](docs/design/jobs.md#persistence-and-composition-gate),
  [unresolved reconstruction](docs/design/jobs.md#explicit-unresolved-reconstruction),
  and [progress evidence](docs/evidence/jobs-progress.md). Follow the applicable
  Timers path when changing the Once adapter's provider contract.
- **Calendar.** Read the Jobs [scheduling contract](docs/design/jobs.md#scheduling-contract)
  and [Saffron qualification](docs/evidence/calendar-saffron.md#selection-and-contract).
  Use the standalone Wasm calendar probe when changing recurrence or its
  dependency graph.
- **Releases.** Read the [release scope](docs/design/release-scope.md#cratesio-completion-target),
  [release operations](docs/operations/releases.md), and
  [qualification release adapters](qualification/README.md#release-adapters).
  Package manifests own independent `ic-timers` and `ic-jobs` versions.
  `ci/cargo-release-groups.json` selects the groups and their changelogs under
  `releases/`. Qualification packages are private.

Read the [consumer requirements and evidence](docs/evidence/consumer-requirements.md)
when a change affects a shared Timers and Jobs contract, the named Canic or Entropy
integrations, or the scope of consumer qualification. Use source evidence as a
dated local observation and preserve the applicable consumer requirements.
Consumer adoption, effect ownership and production budgets remain host-owned.

## Safety and ownership

- **Timers.** Preserve the Wasm Once provider's retained binding, authenticated
  isolated dispatch, owner precedence, bounded pressure, trap and cleanup
  behavior, and explicit recovery. Preserve pre-armed watchdog successor safety
  and upgrade reconstruction. Metrics are opt-in and inert. Recording must
  neither invoke callbacks nor change eligibility.
- **Jobs.** Preserve the opt-in Once adapter's explicit SkipLate or bounded
  CatchUp policy. Host-owned checkpoints reconstruct armed and paused work and
  preserve deadlines, occurrence progress, finite retry budgets, settled cursors,
  and terminal cancellation. Ordinary export refuses running or recovery-required
  work. Unresolved restoration stays blocked. Bounded retries require a
  RetryableFailure outcome or explicit RetrySafe recovery. Recovery uses an exact
  token and Retire or RetrySafe disposition and leaves the job paused. Hosts own
  atomic persistence and fresh-runtime reconstruction. Heap snapshots and Jobs
  coalescing are outside scope. The maintainer permits breaking the legacy Jobs API.
- **Calendar.** Delegate five-field UTC recurrence to Saffron behind the
  opt-in `calendar` feature. Named zones, seconds cron and handwritten recurrence
  workarounds are outside scope.

## Local checks

The root `Cargo.toml` owns product dependencies. Qualification owns its own
catalog and lockfile. Dependencies point from qualification to products only.
Access PocketIC only through `ic-testkit::pocket_ic`. Run
`make lint PACKAGE=<name>` and `make doc PACKAGE=<name>` for focused checks, and
use the shared `make deps-list` and `make deps-update` commands for dependencies.

Include adapters and moved code in reduction measurements. Preserve required
failure behavior and readable formatting when reducing code.
