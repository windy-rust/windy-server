# windy-server canary

Windows x64 and Linux x64 build of [Pumpkin canary](https://github.com/Pumpkin-MC/Pumpkin/commit/42d29bf371804b0165c5bae27a08619187546846), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
