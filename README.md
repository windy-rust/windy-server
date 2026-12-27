# windy-server 0.3.0+26.4-26.70

Windows x64 and Linux x64 build of [Pumpkin 0.3.0+26.4-26.70](https://github.com/Pumpkin-MC/Pumpkin/commit/6f6321a824462476d958f854b29c11bf005e6993), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
