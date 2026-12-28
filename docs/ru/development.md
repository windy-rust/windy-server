# Сборка и тестирование

[English](../en/development.md) · [Все разделы](../README.md)

## Сборка релизной версии

Установите стабильный Rust 1.97 или новее, Git, CMake и компилятор C/C++. Для Debian список пакетов приведён в [Dockerfile](https://github.com/windy-rust/windy-server/blob/main/Dockerfile). В Windows нужны инструменты сборки C++ для Visual Studio и Windows SDK.

```sh
git clone https://github.com/windy-rust/windy-server.git
cd windy-server
```

```sh
cargo build --locked --release -p windy-server --bin windy-server
```

Готовый файл появится в `target/release/windy-server` или `target/release/windy-server.exe`. При первой сборке модуль данных скачивает соответствующий серверный JAR с сайта Mojang и извлекает стандартный набор данных. Если подходящий JAR уже есть, задайте полный путь к нему в переменной `WINDY_SERVER_MINECRAFT_SERVER_JAR` перед сборкой.

Скопируйте исполняемый файл в пустую рабочую папку. Следуйте инструкции [первого подключения](start.md), заменив имя файла из релиза именем, которое создал Cargo.

## Проверка изменений

```sh
cargo check --locked --workspace --all-targets
cargo test --locked -p windy-server-config -p windy-server-util --lib
cargo test --locked -p windy-server-core --lib -- projectile::water:: projectile::fishing_bobber::
```

Если тесту нужна структура в мире или тестовый сценарий, см. [Создание GameTest](https://github.com/windy-rust/windy-server/blob/main/INTEGRATION_TESTING.md). Укажите команду и результат проверки в описании пул-реквеста.

## Изменение документации

[Конфигурация Git Sync](https://github.com/windy-rust/windy-server/blob/main/.gitbook.yaml) указывает на `docs/`. Обновляйте страницы на обоих языках, добавляйте новые главы в `docs/SUMMARY.md` и используйте относительные ссылки внутри руководства. Изображения хранятся в `docs/.gitbook/assets/`.
