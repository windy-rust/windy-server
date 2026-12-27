# windy-server Plugin API Compiler

The compiler reads `#[api]` declarations in [windy-server-plugin-host](../../crates/windy-server-plugin-host) and event definitions in windy-server's core. It generates WIT interfaces, host glue, and SDK bindings.

Cargo runs the compiler when you build the Wasm host. To check API changes, run this from the repository root.

```sh
cargo run --locked -p windy-server-codegen -- api check
```
