use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{info, warn};
use windy_config::ServerConfig;

pub struct TickEngine {
    config: Arc<ServerConfig>,
    tick_count: AtomicU64,
    online_players: Arc<AtomicUsize>,
}

impl TickEngine {
    pub fn new(config: Arc<ServerConfig>, online_players: Arc<AtomicUsize>) -> Self {
        Self {
            config,
            tick_count: AtomicU64::new(0),
            online_players,
        }
    }

    pub fn current_tick(&self) -> u64 {
        self.tick_count.load(Ordering::Acquire)
    }

    pub async fn run(&self, mut shutdown_rx: watch::Receiver<bool>) {
        let target_tps = self.config.gameplay.target_tps.max(1);
        let tick_duration = Duration::from_nanos(1_000_000_000 / target_tps);
        let mut next_tick_time = Instant::now();

        info!(
            "TickEngine started at {} TPS ({:?} per tick)",
            target_tps, tick_duration
        );

        loop {
            if *shutdown_rx.borrow() {
                info!("TickEngine stopping at tick {}", self.current_tick());
                break;
            }

            let tick_start = Instant::now();
            self.step();
            let elapsed = tick_start.elapsed();

            if elapsed > tick_duration {
                warn!(
                    "Server overloaded: tick {} took {:?} (budget {:?})",
                    self.current_tick(),
                    elapsed,
                    tick_duration
                );
                next_tick_time = Instant::now() + tick_duration;
            } else {
                next_tick_time += tick_duration;
                let sleep_for = next_tick_time.saturating_duration_since(Instant::now());
                if !sleep_for.is_zero() {
                    tokio::select! {
                        _ = tokio::time::sleep(sleep_for) => {}
                        _ = shutdown_rx.changed() => {
                            if *shutdown_rx.borrow() {
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    fn step(&self) {
        let _tick = self.tick_count.fetch_add(1, Ordering::AcqRel) + 1;
        let _online = self.online_players.load(Ordering::Relaxed);
    }
}
