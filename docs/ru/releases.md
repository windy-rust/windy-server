# Релизы и контрольные суммы

[English](../en/releases.md) · [Все разделы](../README.md)

Для постоянного мира выбирайте нумерованный релиз. В таблице приведены целевые версии клиентов. Перед скачиванием сверьте версию игры на устройстве.

| Сервер | Java | Bedrock |
| --- | --- | --- |
| [0.3.1](https://github.com/windy-rust/windy-server/releases/tag/0.3.1%2B26.4.1-26.70) | 26.4.1 | 1.26.70 |
| [0.3.0](https://github.com/windy-rust/windy-server/releases/tag/0.3.0%2B26.4-26.70) | 26.4 | 1.26.70 |
| [0.2.2](https://github.com/windy-rust/windy-server/releases/tag/0.2.2%2B26.3-26.60) | 26.3 | 1.26.60 |
| [0.2.1](https://github.com/windy-rust/windy-server/releases/tag/0.2.1%2B26.3-26.51) | 26.3 | 1.26.51 |
| [0.2.0](https://github.com/windy-rust/windy-server/releases/tag/0.2.0%2B26.3-26.51) | 26.3 | 1.26.51 |
| [0.1.0-dev](https://github.com/windy-rust/windy-server/releases/tag/0.1.0-dev%2B26.2-26.45) | 26.2 | 1.26.45 |

[Canary](https://github.com/windy-rust/windy-server/releases/tag/canary) и [Nightly](https://github.com/windy-rust/windy-server/releases/tag/nightly) — предварительные сборки. Запускайте их в отдельной папке. Запишите хеш коммита из `version` и сохраните исполняемый файл. Под тем же тегом может появиться обновлённая сборка.

## Проверьте скачанный файл

Скачайте `checksums.sha256` **из того же релиза**, что и сервер. Оставьте исходные имена файлов. Достаточно проверить строку для своей системы.

**PowerShell** — ожидаемый результат `True`.

```powershell
$expected = (Select-String -Path .\checksums.sha256 -Pattern '  windy-server-X64-Windows\.exe$').Line.Split(' ')[0]
$actual = (Get-FileHash .\windy-server-X64-Windows.exe -Algorithm SHA256).Hash
$actual -eq $expected
```

**Linux** — ожидаемый результат `windy-server-X64-Linux: OK`.

```sh
grep '  windy-server-X64-Linux$' checksums.sha256 | sha256sum --check -
```

Если проверка не прошла, не запускайте файл. Скачайте оба файла из одного релиза ещё раз и повторите проверку.

## Старые сборки

Версии 0.1.x и 0.2.x сразу запускают сервер. Чтобы ограничить первый запуск своим компьютером, заранее создайте в рабочей папке `windy-server.toml` с [настройками для локальной игры](configuration.md). Запустите файл без аргументов, затем введите `stop` и проверьте добавленные настройки. В версиях 0.3.0 и 0.3.1 используйте `--init-settings`.

---

[Настройки сервера →](configuration.md)
