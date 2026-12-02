# Entropy integration qualification

`make qualify-entropy` runs the shipped Entropy 0.7.3 buffered integration
against the Timers source in this checkout. The runner archives [the reviewed
Entropy revision](https://github.com/dragginzgame/ic-entropy/commit/ba636da03740a87c47cb721fbb0befe9d2274737)
under `qualification/target/entropy-integration/` and changes only the staged
workspace's Timers declaration to a local path. It updates the Timers selection
in both staged lockfiles before running locked checks. The Entropy checkout is
read-only and its working tree is excluded from the source inputs.

The archived release supplies its own Toko Tooling 0.47.0 pin and dependency
locks. Its Runtime and guard 0.23.29, Protocol 0.3.11, Metrics 0.30.25, Wire
0.34.2 and Logging 0.26.2 selections qualify the candidate against the shipped
consumer graph. Reassess these selections at the next Entropy revision review.

Prepare Rust 1.100.0 with the Wasm target, Node.js, Git and tar. Use an Entropy
checkout that contains the reviewed commit and a PocketIC 16.1.0 server directory
prepared with Entropy's [qualification setup](https://github.com/dragginzgame/ic-entropy/blob/ba636da03740a87c47cb721fbb0befe9d2274737/qualification/README.md).
By default the runner uses `.tools/pocket-ic-managed` under the Entropy checkout.
Set `ENTROPY_POCKET_IC_DIRECTORY` to an absolute path to select another prepared
directory. The installed driver admits the server and owns its lifecycle. Local
loopback access is required.

```sh
ENTROPY_SOURCE="$(realpath ../ic-entropy)" make qualify-entropy
```

Set `CARGO_NET_OFFLINE=true` when the dependencies are cached and you want an
offline run.

The gate runs Entropy's native tests and native and Wasm Clippy with all features
and with default features disabled. It builds the existing buffered probe for
Wasm and runs Entropy's installed tests. The lifecycle test checks background
fill without a canister update, refill after consumption, query refusal,
contention with a held source, recovery, suspension and resume, upgrade, and
reinstall. See [qualification evidence](../../docs/evidence/entropy-integration.md).
