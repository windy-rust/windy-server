# Server configuration

[Русский](../ru/configuration.md) · [Handbook](../README.md)

Stop the server and open `windy-server.toml` in the directory you launch it from. Replace the settings inside existing sections. A second copy of the same TOML section is an error. Restart the server after saving.

## Local Java example

This example allows up to 12 players, listens only on this computer and disables Bedrock. The distances are example values in chunks. Smaller values reduce the area the server sends or simulates.

```toml
[networking.java]
enabled = true
address = "127.0.0.1:25565"
online_mode = true
motd = "Windmill Valley"
max_players = 12
view_distance = 10
simulation_distance = 6

[networking.bedrock]
enabled = false
```

The generated 0.3.1 file listens on `0.0.0.0:25565` by default. `0.0.0.0` means all local IPv4 interfaces. Give players the actual IP or host name.

## Bedrock on your LAN

Replace the disabled Bedrock section above with the settings below. Use your server's LAN address in place of `192.168.1.20`. If Java players also join from the network, change the Java address separately.

```toml
[networking.bedrock]
enabled = true
online_mode = true
motd = "Windmill Valley"

[networking.bedrock.nethernet]
enabled = true
address = "192.168.1.20:19132"
```

## World and appearance

These options belong at the **top of the file**, before the first section header.

| Option | Default | Effect |
| --- | --- | --- |
| `default_level_name` | `"world"` | Selects the world folder. A new name can create an empty world. |
| `allow_nether` / `allow_end` | `true` | Loads the corresponding dimensions. |
| `white_list` | `false` | Restricts new joins to the [allowlist](operations.md) when enabled. |
| `use_favicon` | `true` | Allows a custom Java server icon. The server ships without one. |

For a custom icon put a **64 × 64 PNG** in the working directory and add `favicon_path = "server-icon.png"` above the first section. Remove the path or set `use_favicon = false` to omit the icon.

Under `[logging]`, `banner = true` and `color = true` enable the startup artwork in a compatible terminal. This setting is independent of the server list icon. Logs go to `logs/latest.log` by default.

Telemetry is off by default. To check it, find `enabled = false` under `[telemetry]`.

---

[Players, backups and updates →](operations.md)
