# Docker Compose

[Русский](../ru/docker.md) · [Handbook](../README.md)

The [Compose file](https://github.com/windy-rust/windy-server/blob/main/docker-compose.yml) builds the checked-out source and mounts `./data` at `/windy-server`. You need Docker with Compose and Git. The commands below assume a new installation on Linux.

## Build and configure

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

The container runs as UID and GID `2613`. For an existing installation, keep the current data directory and check its permissions before proceeding. Using an empty mount starts a new world.

Edit `data/windy-server.toml` on the host. The Compose file publishes Java on TCP `25565` and Bedrock on TCP and UDP `19132`. For a test confined to the host, replace the `ports` list in the service with only `- "127.0.0.1:25565:25565"` and disable Bedrock in TOML. Leave the Java listener inside the container on `0.0.0.0:25565` so port forwarding reaches it.

## Run and stop

```sh
docker compose up -d
docker compose logs -f windy-server
```

Press Ctrl+C to leave the log viewer. To send a command to the server, attach to its console.

```sh
docker compose attach windy-server
```

Type `version` to confirm the build. The supplied restart policy is `unless-stopped`. For a planned shutdown, detach with Ctrl+P, Ctrl+Q and run `docker compose stop -t 120`. Check `docker compose logs --tail 30 windy-server` for the completed save.

Back up the host's `data/` folder before rebuilding. To deploy a changed checkout, run `docker compose up -d --build` and check the log again.

---

[Troubleshooting →](troubleshooting.md)
