# Releases and checksums

[Русский](../ru/releases.md) · [Handbook](../README.md)

Choose a numbered release for a persistent world. Each row lists the client versions targeted by that build. Check the version on the device before picking a download.

| Server | Java | Bedrock |
| --- | --- | --- |
| [0.3.1](https://github.com/windy-rust/windy-server/releases/tag/0.3.1%2B26.4.1-26.70) | 26.4.1 | 1.26.70 |
| [0.3.0](https://github.com/windy-rust/windy-server/releases/tag/0.3.0%2B26.4-26.70) | 26.4 | 1.26.70 |
| [0.2.2](https://github.com/windy-rust/windy-server/releases/tag/0.2.2%2B26.3-26.60) | 26.3 | 1.26.60 |
| [0.2.1](https://github.com/windy-rust/windy-server/releases/tag/0.2.1%2B26.3-26.51) | 26.3 | 1.26.51 |
| [0.2.0](https://github.com/windy-rust/windy-server/releases/tag/0.2.0%2B26.3-26.51) | 26.3 | 1.26.51 |
| [0.1.0-dev](https://github.com/windy-rust/windy-server/releases/tag/0.1.0-dev%2B26.2-26.45) | 26.2 | 1.26.45 |

[Canary](https://github.com/windy-rust/windy-server/releases/tag/canary) and [Nightly](https://github.com/windy-rust/windy-server/releases/tag/nightly) are previews. Test them in a separate directory. Record the commit from `version` and keep a copy of the binary because the same tag can receive a new build.

## Verify the download

Download `checksums.sha256` from **the same release** as the executable. Keep the original file names. You only need the line for your operating system.

**PowerShell** — expect `True`.

```powershell
$expected = (Select-String -Path .\checksums.sha256 -Pattern '  windy-server-X64-Windows\.exe$').Line.Split(' ')[0]
$actual = (Get-FileHash .\windy-server-X64-Windows.exe -Algorithm SHA256).Hash
$actual -eq $expected
```

**Linux** — expect `windy-server-X64-Linux: OK`.

```sh
grep '  windy-server-X64-Linux$' checksums.sha256 | sha256sum --check -
```

If verification fails, do not launch the file. Download both files again from that release and recheck.

## Older builds

The 0.1.x and 0.2.x binaries start directly. To limit the first run to your computer, create `windy-server.toml` in the working directory with the [local Java settings](configuration.md) before launching. Run the binary without arguments, then use `stop` and review the generated defaults. Use `--init-settings` on 0.3.0 and 0.3.1.

---

[Server configuration →](configuration.md)
