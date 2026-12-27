# windy-server nightly

Windows x64 and Linux x64 build of [Pumpkin nightly](https://github.com/Pumpkin-MC/Pumpkin/commit/7e06dabc26eec3233cf2480e1c54fbecb8078135), adapted for windy-server on 2026-12-27. The server name, configuration, commands and build paths have changed. The original source is licensed under [GPL-3.0-only](LICENSE). See the included notices for third-party components.

Build from source with stable Rust, CMake and a C/C++ toolchain.

```sh
cargo build --locked --release -p windy-server --bin windy-server
```
