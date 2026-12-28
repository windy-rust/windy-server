# Build and test

[Русский](../ru/development.md) · [Handbook](../README.md)

## Compile a release

Use stable Rust 1.97 or newer, Git, CMake and a C/C++ toolchain. On Linux, the [Dockerfile](https://github.com/windy-rust/windy-server/blob/main/Dockerfile) lists build packages for Debian. On Windows, install the Visual Studio C++ build tools and Windows SDK.

```sh
git clone https://github.com/windy-rust/windy-server.git
cd windy-server
```

```sh
cargo build --locked --release -p windy-server --bin windy-server
```

Cargo writes `target/release/windy-server` or `target/release/windy-server.exe`. On the first build, the data crate downloads the matching Minecraft server JAR from Mojang to extract the vanilla data pack. To use a local JAR, set `WINDY_SERVER_MINECRAFT_SERVER_JAR` to its full path before building.

Copy the binary into an empty working directory and follow [First connection](start.md). Use the file name Cargo produced in place of the release asset name.

## Check a change

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p windy-server-config -p windy-server-util --lib
cargo test --locked -p windy-server-core --lib -- projectile::water:: projectile::fishing_bobber::
```

For tests that need a world structure or a test instance, see [Creating a GameTest](https://github.com/windy-rust/windy-server/blob/main/INTEGRATION_TESTING.md). Include the command and result in your pull request.

## Edit this handbook

The [Git Sync configuration](https://github.com/windy-rust/windy-server/blob/main/.gitbook.yaml) points to `docs/`. Keep English and Russian pages in sync, add new pages to `docs/SUMMARY.md` and use relative paths for internal links. Keep images in `docs/.gitbook/assets/`.
