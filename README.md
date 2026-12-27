# windy-server 0.3.1+26.4.1-26.70

Windows x64 and Linux x64 build of [Pumpkin 0.3.1+26.4.1-26.70](https://github.com/Pumpkin-MC/Pumpkin/commit/07c5eb107981e8d8128d55bffa96ed9d1b480b6d), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
