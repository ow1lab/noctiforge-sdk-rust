# NoctiForge Rust SDK

Enter the project environment with `devenv shell`. Native checks use
`cargo check --workspace`; WASI checks use `cargo check-wasm` (or
`cargo check --workspace --target wasm32-wasip1`). Do not set a global Cargo
target: proc macros and build scripts must still run on the host.

The shared protocol currently enables Tonic's default transport feature
unconditionally. Until that dependency gates transport off for WASM, WASI
builds cannot complete (Tokio rejects transport features on wasm32).