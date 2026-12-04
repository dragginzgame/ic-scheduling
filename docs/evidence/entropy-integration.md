# Entropy consumer qualification

## Released Entropy integration — 2026-12-02

[Scheduling #8](https://github.com/dragginzgame/ic-scheduling/issues/8) replaces
the migration fixture with [Entropy 0.7.3 source](https://github.com/dragginzgame/ic-entropy/commit/ba636da03740a87c47cb721fbb0befe9d2274737).
The staged product and qualification lockfiles changed only the Timers source
from registry 0.46.19 to the local 0.46.19 candidate at Scheduling base
`1eded00`. The installed test source matched the Entropy revision byte for byte.

The offline `make qualify-entropy` run passed all-feature and fresh-only native
tests, strict native and Wasm Clippy, and both installed tests on prepared
PocketIC 16.1.0 with Testkit 0.111.0. The lifecycle test observed background fill,
refill after consumption, busy-source refusal and recovery, suspension and resume,
upgrade, and reinstall. Its Wasm SHA-256 was
`4640d618ed541a412eedadff4da00cc65be85319323dde8eef44e99e8e001817`.
See the [current runner instructions](../../qualification/entropy-integration/README.md).

## Historical migration evidence

The original migration, supplier compatibility observations, and artifact
hashes remain in the [recorded historical evidence](https://github.com/dragginzgame/ic-scheduling/blob/55e637a812332aef538e41867066d4e0df3b63f2/docs/evidence/entropy-integration.md#historical-platform-cohort--2026-11-17).
The current gate uses the released Entropy consumer described above.
