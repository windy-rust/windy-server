use std::{env, net::SocketAddr, process::ExitCode};
use tokio::net::TcpListener;
use windy_network::{ServerStatus, serve};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("windy-core failed: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = env::var("WINDY_BIND")
        .unwrap_or_else(|_| "0.0.0.0:25565".to_owned())
        .parse()?;
    let listener = TcpListener::bind(address).await?;
    let actual_address = listener.local_addr()?;
    println!("Windy-Core by w1se listening on {actual_address}");
    tokio::select! {
        result = serve(listener, ServerStatus {
            description: "Windy-Core server".to_owned(),
            max_players: 20,
            online_players: 0,
        }) => result?,
        result = tokio::signal::ctrl_c() => result?,
    }
    Ok(())
}
