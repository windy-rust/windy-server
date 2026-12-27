# windy-server 0.2.2+26.3-26.60

Windows x64 and Linux x64 build of [Pumpkin 0.2.2+26.3-26.60](https://github.com/Pumpkin-MC/Pumpkin/commit/eda69440e6369c5f8a05c3f69fc809c40dab93a6), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
