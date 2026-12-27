# windy-server 0.2.0+26.3-26.51

Windows x64 and Linux x64 build of [Pumpkin 0.2.0+26.3-26.51](https://github.com/Pumpkin-MC/Pumpkin/commit/204a94ed895f041a845630d5a23c094705a0704e), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
