mod engine;

use engine::TickEngine;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;
use tokio::signal;
use tokio::sync::watch;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use windy_config::ServerConfig;
use windy_entities::PlayerRegistry;
use windy_network::NetworkServer;
use windy_world::World;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    info!("Booting Windy-Core by w1se...");

    let config = Arc::new(ServerConfig::load_or_create("config/server.toml")?);
    let online_players = Arc::new(AtomicUsize::new(0));
    let world = Arc::new(World::new_flat(&config.gameplay.world_name));
    let players = Arc::new(PlayerRegistry::new());
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    let network = NetworkServer::new(
        Arc::clone(&config),
        Arc::clone(&online_players),
        Arc::clone(&world),
        Arc::clone(&players),
        shutdown_tx.clone(),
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
    ));
    let engine_shutdown = shutdown_rx.clone();
    let engine_handle = tokio::spawn(async move {
        engine.run(engine_shutdown).await;
    });

    signal::ctrl_c().await?;
    info!("Shutdown signal received, stopping Windy-Core...");
    let _ = shutdown_tx.send(true);

    let _ = tokio::join!(network_handle, engine_handle);
    info!("Windy-Core stopped cleanly.");

    Ok(())
}
