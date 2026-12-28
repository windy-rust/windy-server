# First connection

[Русский](../ru/start.md) · [Handbook](../README.md)

## 1. Prepare a folder

Download the [Windows x64 executable](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Windows.exe) or [Linux x64 binary](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Linux). Put it in an empty folder, [verify the checksum](releases.md), and open a terminal in that folder. Keep using this folder on every restart.

## 2. Create the configuration

These commands target 0.3.1. On 0.1.x and 0.2.x, follow the [older build instructions](releases.md).

**Windows · PowerShell**

```powershell
.\windy-server-X64-Windows.exe --init-settings
```

**Linux**

```sh
chmod +x windy-server-X64-Linux
./windy-server-X64-Linux --init-settings
```

The program writes `windy-server.toml` and exits. For a Java test on this computer, replace the existing `address` under `[networking.java]` with `"127.0.0.1:25565"` and set `enabled = false` in `[networking.bedrock]`. Leave online mode enabled. [See the annotated example](configuration.md).

## 3. Start and join

On Windows run `.\windy-server-X64-Windows.exe`. On Linux run `./windy-server-X64-Linux`. Wait for `Server is now running`. The lines below are from a local 0.3.1 run.

```text
INFO All worlds loaded successfully.
INFO Server is now running. Connect using port: Java Edition: 127.0.0.1:25565
```

In Java Edition, open **Multiplayer → Direct Connection**, enter `127.0.0.1:25565` and join. In the server terminal, enter `list` to see connected players. Type `stop` and wait for `Completed save!` before closing the terminal.

## 4. Connect another device

Stop the server before editing the file. On a private LAN, use the host's LAN address instead of `127.0.0.1` in the Java setting. If the host is `192.168.1.20`, the Java client connects to `192.168.1.20:25565`.

For Bedrock, turn `[networking.bedrock]` back on and check `[networking.bedrock.nethernet]`. Set its `address` to the host's LAN IP and port `19132`. Restart. In a Bedrock client with **Add Server**, enter the host IP and port separately. The default transport uses both TCP and UDP on this port.

Keep the test on your LAN. If joining fails, [check the listening address and port](troubleshooting.md).

---

[Releases and checksums →](releases.md)
