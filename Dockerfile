FROM rust:slim-bookworm AS builder
RUN apt-get update && apt-get install -y --no-install-recommends cmake clang pkg-config libssl-dev git ca-certificates
WORKDIR /src
COPY . .
RUN cargo build --locked --release -p windy-server

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/windy-server /usr/local/bin/windy-server
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates netcat-openbsd && \
    rm -rf /var/lib/apt/lists/* && \
    groupadd -g 2613 windy-server && \
    useradd -u 2613 -g windy-server -m -d /windy-server windy-server && \
    chown -R windy-server:windy-server /windy-server

WORKDIR /windy-server
USER windy-server:windy-server

ENV RUST_BACKTRACE=1
EXPOSE 25565 19132 19132/udp

ENTRYPOINT [ "windy-server" ]

HEALTHCHECK --interval=30s --timeout=3s --retries=3 \
    CMD nc -z 127.0.0.1 25565 || exit 1
