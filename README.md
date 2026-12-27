# windy-server

A Minecraft server written in Rust for Java and Bedrock clients. This fork is based on [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin).

## Run from source

Install stable Rust 1.97 or newer, a C/C++ toolchain and CMake. The first build downloads the Minecraft 26.4.1 data pack from Mojang. For a local server JAR, set `WINDY_SERVER_MINECRAFT_SERVER_JAR` to its path.

```sh
cargo run --locked --release -p windy-server -- --init-settings
cargo run --locked --release -p windy-server
```

The first command creates `windy-server.toml` in the working directory. Review the settings before starting the server. Telemetry is disabled by default. If migrating from an existing installation, back up the world and copy your configuration to the new filename. Check the telemetry section and update command permissions to use the `windy-server:` namespace.

Use `/windy-server` or `/version` to see the running version. The release binary is in `target/release/`.

## Docker

Run `docker compose up --build` to compile and start the server. Make the mounted `./data` directory writable by UID and GID 2613. The Compose file exposes TCP 25565 and TCP/UDP 19132.

## Development

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p windy-server-config -p windy-server-util --lib
```

See [integration testing](INTEGRATION_TESTING.md) for GameTests. The plugin WIT namespace and C interface names retain their upstream identifiers for compatibility.

## Attribution and license

Based on the work of the Pumpkin contributors. Modified on 2026-12-27 for windy-server, including package names, commands, configuration, console output and container builds. The original account linking and sponsorship integrations were removed.

The server is licensed under [GPL-3.0-only](LICENSE). See [asset notices and plugin licenses](assets/NOTICE.md) for exceptions and third-party credits.
