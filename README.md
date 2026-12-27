# windy-server 0.1.0-dev+26.2-26.45

Windows x64 and Linux x64 build of [Pumpkin 0.1.0-dev+26.2-26.45](https://github.com/Pumpkin-MC/Pumpkin/commit/8d0d0d311778cb0aecb5fc957d571a38f286fda0), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
