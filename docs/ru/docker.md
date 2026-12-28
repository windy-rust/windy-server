# Docker Compose

[English](../en/docker.md) · [Все разделы](../README.md)

[Файл Compose](https://github.com/windy-rust/windy-server/blob/main/docker-compose.yml) собирает сервер из текущего исходного кода и подключает каталог `./data` по пути `/windy-server`. Нужны Git и Docker с Compose. Команды рассчитаны на новую установку в Linux.

## Сборка и настройка

```sh
git clone https://github.com/windy-rust/windy-server.git
cd windy-server
```

```sh
mkdir data
sudo chown 2613:2613 ./data
docker compose build
docker compose run --rm windy-server --init-settings
```

Контейнер работает с UID и GID `2613`. Для существующей установки оставьте прежнюю папку данных и проверьте права на неё. При подключении пустого каталога сервер создаст новый мир.

Отредактируйте `data/windy-server.toml` на хосте. Compose публикует Java на TCP `25565`, а Bedrock — на TCP и UDP `19132`. Для теста на одном компьютере оставьте в списке `ports` только строку `- "127.0.0.1:25565:25565"` и отключите Bedrock в TOML. Адрес Java внутри контейнера оставьте `0.0.0.0:25565`, чтобы работал проброс порта.

## Запуск и остановка

```sh
docker compose up -d
docker compose logs -f windy-server
```

Нажмите Ctrl+C для выхода из просмотра журнала. Для ввода команд подключитесь к консоли сервера.

```sh
docker compose attach windy-server
```

Проверьте сборку командой `version`. В Compose задан автоматический перезапуск `unless-stopped`. Для плановой остановки отсоединитесь клавишами Ctrl+P, Ctrl+Q и выполните `docker compose stop -t 120`. Проверьте завершение сохранения командой `docker compose logs --tail 30 windy-server`.

Перед пересборкой сохраните копию каталога `data/` на хосте. Чтобы запустить изменённый код, выполните `docker compose up -d --build` и проверьте журнал.

---

[Решение проблем →](troubleshooting.md)
