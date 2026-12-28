<p align="center">
  <img src="docs/.gitbook/assets/daybreak.png" width="100%" alt="windy-server — a windmill above a river at sunrise">
</p>

<p align="center">
  <strong>English</strong>　·　<a href="README.ru.md">Русский</a>　 / 　<a href="docs/README.md">Documentation</a>　·　<a href="https://github.com/windy-rust/windy-server/releases">Releases</a>　·　<a href="https://github.com/windy-rust/windy-server/issues">Issues</a>
</p>

# windy-server

Run a Minecraft world for **Java and Bedrock** players with one Rust executable. The server reads a single TOML file and keeps the world in its working directory. You can run a release build without installing Rust or a JVM.

> [!NOTE]
> windy-server is in active development. Test a copy of your world before upgrading. Some game mechanics and client features are still in progress.

## Download

| Windows x64 | Linux x64 | Verify |
| :--- | :--- | :--- |
| [**Download .exe**](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Windows.exe) | [**Download binary**](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Linux) | [SHA-256 checksums](https://github.com/windy-rust/windy-server/releases/latest/download/checksums.sha256) |

These links follow the [latest stable release](https://github.com/windy-rust/windy-server/releases/latest). The [0.3.1 build](https://github.com/windy-rust/windy-server/releases/tag/0.3.1%2B26.4.1-26.70) targets Java **26.4.1** and Bedrock **1.26.70**. [Compare versions and verify your download →](docs/en/releases.md)

## Start a world

Put the download in an empty folder and open a terminal there. Generate `windy-server.toml` with the commands for your platform.

**Windows · PowerShell**

```powershell
.\windy-server-X64-Windows.exe --init-settings
```

**Linux**

```sh
chmod +x windy-server-X64-Linux
./windy-server-X64-Linux --init-settings
```

For a first test on your own computer, set `address = "127.0.0.1:25565"` under `[networking.java]` and `enabled = false` under `[networking.bedrock]`. Save the file. Run the same executable **without** `--init-settings` and connect from Java Edition at `127.0.0.1:25565`.

Type `version` in the server console to check the build. Use `stop` to save the world and exit.

## Server handbook

| I want to… | Read |
| :--- | :--- |
| Join from a second computer or a Bedrock client | [First connection](docs/en/start.md) |
| Set the MOTD, change distances or use a custom icon | [Configuration](docs/en/configuration.md) |
| Invite players, back up a world or roll back an update | [Administration](docs/en/operations.md) |
| Build a container and keep saves across restarts | [Docker Compose](docs/en/docker.md) |
| Fix a connection problem or a missing world | [Troubleshooting](docs/en/troubleshooting.md) |
| Compile the server or write a GameTest | [Development](docs/en/development.md) |

![A fishing float beside a lantern-lit jetty at night](docs/.gitbook/assets/moonrise.png)

## Contributing

Start with the [build guide](docs/en/development.md) and [GameTest examples](INTEGRATION_TESTING.md). For a [bug report](https://github.com/windy-rust/windy-server/issues/new), include the build, client edition and version, steps to reproduce, and the relevant log lines. Remove private data first.

## License and credits

[GPL-3.0-only](LICENSE) · [Asset notices and plugin licenses](assets/NOTICE.md) · [Original contributors](https://api.github.com/repositories/834966974/contributors)

On 2026-12-27, this fork changed package names, commands, configuration, console output and container builds, and removed account linking and sponsorship integrations. The plugin WIT namespace and C interface names retain their upstream identifiers for compatibility.
