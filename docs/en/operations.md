# Players, backups and updates

[Русский](../ru/operations.md) · [Handbook](../README.md)

## Invite players

Enter commands directly in the server terminal. In game, prefix commands with `/` and use an account with the appropriate permission. Replace `Alex` with the actual player name. Check the list before turning it on.

```text
whitelist add Alex
whitelist list
whitelist on
```

Set the top-level `white_list = true` in `windy-server.toml` while the server is stopped to keep the restriction after a restart. Confirm the list with `whitelist list`.

| Console command | Purpose |
| --- | --- |
| `version` | Show the server build, commit and Java protocol. |
| `list` | See who is online. |
| `help` | See available commands. |
| `whitelist remove Alex` | Remove a player from the list. |
| `stop` | Save all dimensions and shut down. |

## Back up a world

1. Run `stop`. Wait for `Completed save!` and for the process to exit.
2. Copy the entire working directory to a dated folder **outside** the live directory. For Compose, copy the mounted `data/` folder on the host.
3. Check that the backup contains the folder named by `default_level_name`, `windy-server.toml`, the `data/` folder with player lists and any `plugins/`. Keep the Bedrock identity key private if present.
4. Save the current executable and its checksum with the backup. A tag may be updated in place.

## Update or roll back

[Verify the new binary](releases.md), then start it in a copy of the backup with the original server stopped. Check `version`, join the world, inspect a familiar location and confirm your inventory. Stop the test server before updating the live directory.

If an update fails, restore the saved directory **and its matching executable** into a clean location. Start from that directory. Opening a world already written by a newer build with an older binary can damage the save.

![A fishing float at the village pier after dark](../.gitbook/assets/moonrise.png)

---

[Docker Compose →](docker.md)
