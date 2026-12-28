# Troubleshooting

[Русский](../ru/troubleshooting.md) · [Handbook](../README.md)

## The program closes immediately

`--init-settings` is a one-time command. Start the binary without it in an open terminal so errors remain visible. If Linux reports `Permission denied`, run `chmod +x windy-server-X64-Linux`. If the file is for the wrong platform, [download the matching x64 build](releases.md).

## The client cannot connect

1. Check `logs/latest.log` for `Server is now running` and read the actual listening address.
2. On the host, try Java at `127.0.0.1:25565` if the server listens on loopback or all interfaces. On another device, use the host's LAN IP. A listener bound only to `127.0.0.1` will reject remote connections.
3. Match the client edition and [target version](releases.md). Java uses TCP `25565` by default. Bedrock uses its own listener. Check both `[networking.bedrock]` and `[networking.bedrock.nethernet]` and the TCP/UDP mapping for `19132`.
4. If the log reports an address already in use, check for a second instance. Set a different port and include it when connecting.

## The world looks new

Stop immediately. Check the directory you started in and `default_level_name`. In Docker, inspect the host path mounted at `/windy-server`. Find the original `level.dat` and restore a [backup](operations.md) in a separate folder if necessary.

## The console or server list looks different

The colored banner needs an interactive terminal. A plain log in a service or redirected terminal is expected. No default icon is sent. Check [icon and banner settings](configuration.md) separately.

## Report a gameplay issue

Include the output of `version`, client edition, operating system, and steps that work on a fresh world. For a bow issue, compare a shot through air with one through shallow water. For a fishing rod issue, say whether the float appears, moves and reels back in. Attach only the relevant log lines with private details removed.

[Open an issue](https://github.com/windy-rust/windy-server/issues/new)

---

[Build and test →](development.md)
