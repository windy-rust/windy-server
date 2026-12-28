<p align="center">
  <img src="docs/.gitbook/assets/daybreak.png" width="100%" alt="windy-server — мельница над рекой на рассвете">
</p>

<p align="center">
  <a href="README.md">English</a>　·　<strong>Русский</strong>　 / 　<a href="docs/README.md">Документация</a>　·　<a href="https://github.com/windy-rust/windy-server/releases">Релизы</a>　·　<a href="https://github.com/windy-rust/windy-server/issues">Ошибки</a>
</p>

# windy-server

Сервер Minecraft на Rust для совместной игры с **Java и Bedrock Edition**. Для запуска достаточно одного исполняемого файла. Устанавливать Rust или JVM не нужно. Настройки хранятся в TOML, а мир — в рабочей папке сервера.

> [!NOTE]
> Сервер в активной разработке. Часть игровой механики и функций клиентов ещё дорабатывается. Перед обновлением проверьте новую версию на копии мира.

## Скачать

| Windows x64 | Linux x64 | Проверка |
| :--- | :--- | :--- |
| [**Скачать .exe**](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Windows.exe) | [**Скачать бинарный файл**](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Linux) | [Контрольные суммы SHA-256](https://github.com/windy-rust/windy-server/releases/latest/download/checksums.sha256) |

Ссылки ведут на [последний стабильный релиз](https://github.com/windy-rust/windy-server/releases/latest). [Сборка 0.3.1](https://github.com/windy-rust/windy-server/releases/tag/0.3.1%2B26.4.1-26.70) рассчитана на Java **26.4.1** и Bedrock **1.26.70**. [Как выбрать версию и проверить файл →](docs/ru/releases.md)

## Запустить мир

Положите скачанный файл в пустую папку и откройте в ней терминал. Создайте `windy-server.toml` командой для своей системы.

**Windows · PowerShell**

```powershell
.\windy-server-X64-Windows.exe --init-settings
```

**Linux**

```sh
chmod +x windy-server-X64-Linux
./windy-server-X64-Linux --init-settings
```

Для первой проверки на своём компьютере задайте `address = "127.0.0.1:25565"` в секции `[networking.java]` и `enabled = false` в `[networking.bedrock]`. Сохраните файл. Запустите тот же исполняемый файл **без** `--init-settings` и подключитесь из Java Edition к `127.0.0.1:25565`.

Команда `version` в консоли покажет версию сборки. Чтобы сохранить мир и выйти, введите `stop`.

## Руководство администратора

| Задача | Раздел |
| :--- | :--- |
| Зайти с другого компьютера или из Bedrock Edition | [Первое подключение](docs/ru/start.md) |
| Изменить описание сервера, дальность обзора или иконку | [Настройки](docs/ru/configuration.md) |
| Пригласить игроков, сделать резервную копию или откатить обновление | [Управление сервером](docs/ru/operations.md) |
| Запустить контейнер и сохранить мир при пересоздании | [Docker Compose](docs/ru/docker.md) |
| Найти причину ошибки подключения или пропажи мира | [Решение проблем](docs/ru/troubleshooting.md) |
| Собрать сервер или написать GameTest | [Разработка](docs/ru/development.md) |

![Поплавок у освещённой пристани ночью](docs/.gitbook/assets/moonrise.png)

## Участие в разработке

Начните с [инструкции по сборке](docs/ru/development.md) и [примеров GameTest](INTEGRATION_TESTING.md). В [отчёте об ошибке](https://github.com/windy-rust/windy-server/issues/new) укажите сборку, издание и версию клиента, шаги для воспроизведения и нужные строки лога. Удалите личные данные перед отправкой.

## Лицензия и авторы

[GPL-3.0-only](LICENSE) · [Лицензии ресурсов и плагинов](assets/NOTICE.md) · [Авторы исходного проекта](https://api.github.com/repositories/834966974/contributors)

27 декабря 2026 года в этом форке изменились названия пакетов, команды, конфигурация, консоль и сборка контейнеров. Интеграции для привязки аккаунтов и спонсорства удалены. Для совместимости сохранены исходное пространство имён WIT и имена интерфейсов C.
