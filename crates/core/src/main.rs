mod engine;

use engine::TickEngine;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::signal;
use tokio::sync::watch;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use windy_commands::{execute_command, CommandContext, CommandSource};
use windy_config::ServerConfig;
use windy_entities::{PlayerRegistry, ServerMetrics};
use windy_network::NetworkServer;
use windy_world::World;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    info!("Booting Windy-Core by w1se...");

    let boot_time = Instant::now();
    let config = Arc::new(ServerConfig::load_or_create("config/server.toml")?);
    let online_players = Arc::new(AtomicUsize::new(0));
    let world = Arc::new(World::new_flat(&config.gameplay.world_name));
    let players = Arc::new(PlayerRegistry::new());
    let metrics = Arc::new(ServerMetrics::new(config.gameplay.view_distance));
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let network = NetworkServer::new(
        Arc::clone(&config),
        Arc::clone(&online_players),
        Arc::clone(&world),
        Arc::clone(&players),
        Arc::clone(&metrics),
        shutdown_tx.clone(),
        boot_time,
    );
    let net_shutdown = shutdown_rx.clone();
    let network_handle = tokio::spawn(async move {
        if let Err(err) = network.run(net_shutdown).await {
            error!("Network server terminated with error: {}", err);
        }
    });

    let engine = Arc::new(TickEngine::new(
        Arc::clone(&config),
        Arc::clone(&online_players),
        Arc::clone(&metrics),
    ));
    let engine_shutdown = shutdown_rx.clone();
    let engine_handle = tokio::spawn(async move {
        engine.run(engine_shutdown).await;
    });

    let console_players = Arc::clone(&players);
    let console_world = Arc::clone(&world);
    let console_config = Arc::clone(&config);
    let console_metrics = Arc::clone(&metrics);
    let console_shutdown_tx = shutdown_tx.clone();
    let mut console_shutdown_rx = shutdown_rx.clone();
    tokio::spawn(async move {
        let stdin = tokio::io::stdin();
        let mut lines = BufReader::new(stdin).lines();
        loop {
            tokio::select! {
                line_res = lines.next_line() => {
                    match line_res {
                        Ok(Some(line)) => {
                            let trimmed = line.trim();
                            if !trimmed.is_empty() {
                                execute_command(
                                    trimmed,
                                    CommandContext {
                                        source: CommandSource::Console,
                                        players: &console_players,
                                        world: &console_world,
                                        config: &console_config,
                                        metrics: &console_metrics,
                                        boot_time,
                                        shutdown_tx: &console_shutdown_tx,
                                    },
                                );
                            }
                        }
                        Ok(None) | Err(_) => break,
                    }
                }
                _ = console_shutdown_rx.changed() => {
                    if *console_shutdown_rx.borrow() {
                        break;
                    }
                }
            }
        }
    });

    let mut term_rx = shutdown_rx.clone();
    tokio::select! {
        _ = signal::ctrl_c() => {
            info!("Shutdown signal received, stopping Windy-Core...");
            let _ = shutdown_tx.send(true);
        }
        _ = term_rx.changed() => {
            if *term_rx.borrow() {
                info!("Stop command received, stopping Windy-Core...");
            }
        }
    }

    let _ = tokio::join!(network_handle, engine_handle);
    info!("Windy-Core stopped cleanly.");

    Ok(())
}
