# Первое подключение

[English](../en/start.md) · [Все разделы](../README.md)

## 1. Подготовьте папку

Скачайте файл для [Windows x64](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Windows.exe) или [Linux x64](https://github.com/windy-rust/windy-server/releases/latest/download/windy-server-X64-Linux). Положите его в пустую папку, [проверьте контрольную сумму](releases.md) и откройте здесь терминал. В дальнейшем запускайте сервер из этой же папки.

## 2. Создайте конфигурацию

Команды ниже рассчитаны на 0.3.1. Для 0.1.x и 0.2.x есть [отдельная инструкция](releases.md).

**Windows · PowerShell**

```powershell
.\windy-server-X64-Windows.exe --init-settings
```

**Linux**

```sh
chmod +x windy-server-X64-Linux
./windy-server-X64-Linux --init-settings
```

Программа создаст `windy-server.toml` и завершит работу. Для проверки через Java на этом компьютере измените значение `address` в секции `[networking.java]` на `"127.0.0.1:25565"`. В секции `[networking.bedrock]` задайте `enabled = false`. Оставьте проверку аккаунтов включённой. [Пример с пояснениями](configuration.md).

## 3. Запустите сервер и войдите в мир

В Windows выполните `.\windy-server-X64-Windows.exe`, в Linux — `./windy-server-X64-Linux`. Дождитесь сообщения `Server is now running`. Вот две строки из тестового запуска 0.3.1.

```text
INFO All worlds loaded successfully.
INFO Server is now running. Connect using port: Java Edition: 127.0.0.1:25565
```

В Java Edition откройте **Сетевая игра → Прямое подключение**, введите `127.0.0.1:25565` и войдите в мир. Команда `list` в консоли сервера покажет игроков. Для остановки введите `stop` и дождитесь `Completed save!`, прежде чем закрывать терминал.

## 4. Подключите другое устройство

Остановите сервер. В настройках Java замените `127.0.0.1` на локальный адрес компьютера с сервером. Например, если его адрес `192.168.1.20`, игроки в вашей сети вводят `192.168.1.20:25565`.

Для Bedrock снова включите `[networking.bedrock]` и проверьте секцию `[networking.bedrock.nethernet]`. В `address` укажите локальный IP сервера и порт `19132`. Перезапустите сервер. В клиенте Bedrock с кнопкой **Добавить сервер** введите адрес и порт в отдельные поля. По умолчанию этот порт используется и для TCP, и для UDP.

Сначала проверьте подключение в своей локальной сети. Если войти не получилось, [сверьте адрес и порт](troubleshooting.md).

---

[Релизы и контрольные суммы →](releases.md)
