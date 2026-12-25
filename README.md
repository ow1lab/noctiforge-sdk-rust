# NoctiForge Rust SDK

## Build and check

Enter the project environment with `devenv shell`. It provides Rust, the
`wasm32-wasip1` target, Clippy, rustfmt, and `protoc`. Do not set a global Cargo
target: proc macros and build scripts must still run on the host.

From the SDK repository root:

```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --workspace --target wasm32-wasip1
```

The build produces the macro-generated echo guest at
`target/wasm32-wasip1/debug/echo.wasm`. `cargo check-wasm` (or
`cargo check --locked --workspace --target wasm32-wasip1`) is useful for a quick
check, but does **not** produce the guest artifact needed below. The echo example
is WASM-only; the SDK's handler unit tests still run natively.

The protocol dependency is pinned in `sdk/Cargo.toml` and `Cargo.lock` to Core
revision `b69ed5fae38673b8f3da31a2f52372862a85d373`, which includes target-specific
Tonic features and disables generated transport code for WASM. Updating that pin
requires updating the lockfile and rerunning both the SDK checks and the real-guest
test below.

## Verify the guest with Core

Use a separate checkout of `ow1lab/NoctiForge` at the matching tested revision
`b69ed5fae38673b8f3da31a2f52372862a85d373`. In that checkout, enter its environment
with `nix develop`, then run:

```sh
# Replace this with the absolute path to the artifact built above.
export NOCTIFORGE_SDK_WASM=/absolute/path/to/noctiforge-sdk-rust/target/wasm32-wasip1/debug/echo.wasm
cargo test --locked -p runtime-wasm --test sdk invokes_rust_sdk_echo -- --ignored --exact
```

The test is ignored by default, so `--ignored` is required. It loads the actual
compiled SDK guest into Core's WASM runtime and checks a successful greeting,
`echo/empty_message`, `sdk/invalid_request`, `sdk/missing_context`, and a successful
invocation afterward using the same instance. A passing run reports **1 passed,
0 failed, 0 ignored**; native SDK tests alone do not verify this integration.

### Verified compatibility

The commands above passed with:

| Component | Revision / version |
| --- | --- |
| Core runtime and SDK protocol dependency | `b69ed5fae38673b8f3da31a2f52372862a85d373` |
| SDK Rust toolchain | `nightly-2026-12-02`, `rustc 1.102.0-nightly (852931e6d 2026-12-01)` |
| Core Rust toolchain | `nightly-2026-11-11` (Core's `rust-toolchain.toml`) |
| Protocol compiler | `libprotoc 36.2` |
| Guest build | `wasm32-wasip1`, debug profile, checked-in SDK `Cargo.lock` |

These are tested versions, not a guarantee of compatibility with other Core
revisions or toolchains. Keep the protocol and runtime revisions aligned when
repeating verification.
