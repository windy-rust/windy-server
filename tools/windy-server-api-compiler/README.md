# windy-server Plugin API Compiler

The compiler reads `#[api]` declarations in [windy-server-plugin-host](../../crates/windy-server-plugin-host) and event definitions in windy-server's core. It generates WIT interfaces, host glue, and SDK bindings.

See the [Plugin API Compiler guide](https://docs.pumpkinmc.org/developer/plugins/api-compiler) to add a function, expose an event, or check compatibility with older plugins.

Cargo runs the compiler when you build the Wasm host. To check API changes, run this from the repository root.

```sh
cargo run --locked -p windy-server-codegen -- api check
```
