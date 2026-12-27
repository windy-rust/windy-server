# windy-server 0.2.1+26.3-26.51

Windows x64 and Linux x64 build of [Pumpkin 0.2.1+26.3-26.51](https://github.com/Pumpkin-MC/Pumpkin/commit/224f9f8144ca53a8d0800acb87607d714196e2a6), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
