# Windy-Core

Windy-Core is an independent Minecraft Java Edition server project written in Rust by w1se.

The initial workspace contains a Minecraft 1.21.11 protocol crate, an asynchronous TCP status server, and the `windy-core` executable. The server currently supports the server-list handshake, status response, and ping/pong exchange. It does not accept player logins yet.

Run with `cargo run -p windy-core`. The listener defaults to `0.0.0.0:25565`; set `WINDY_BIND` to override it.
