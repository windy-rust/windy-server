use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{info, warn};
use windy_config::ServerConfig;
use windy_entities::ServerMetrics;

pub struct TickEngine {
    config: Arc<ServerConfig>,
    online_players: Arc<AtomicUsize>,
    metrics: Arc<ServerMetrics>,
}

impl TickEngine {
    pub fn new(
        config: Arc<ServerConfig>,
        online_players: Arc<AtomicUsize>,
        metrics: Arc<ServerMetrics>,
    ) -> Self {
        Self {
            config,
            online_players,
            metrics,
        }
    }

    pub async fn run(&self, mut shutdown_rx: watch::Receiver<bool>) {
        let target_tps = self.config.gameplay.target_tps.max(1);
        let tick_duration = Duration::from_secs_f64(1.0 / (target_tps as f64));
        let mut interval = tokio::time::interval(tick_duration);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        let mut tick_counter: u64 = 0;

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    let tick_start = Instant::now();
                    tick_counter += 1;

                    let elapsed_us = tick_start.elapsed().as_micros() as u64;
                    self.metrics.record_tick(elapsed_us);

                    let elapsed_ms = elapsed_us / 1000;
                    if elapsed_ms >= self.config.optimization.watchdog_warn_ms {
                        self.metrics.watchdog_warnings.fetch_add(1, Ordering::Relaxed);
                        warn!(
                            "Watchdog: tick #{} took {}ms (budget {}ms)",
                            tick_counter,
                            elapsed_ms,
                            self.config.optimization.watchdog_warn_ms
                        );
                    }

                    if self.config.optimization.adaptive_view_distance
                        && tick_counter % (target_tps as u64 * 5) == 0
                    {
                        let snap = self.metrics.snapshot(target_tps);
                        let current_vd = self.metrics.effective_view_distance.load(Ordering::Relaxed);
                        let max_vd = self.config.gameplay.view_distance;
                        let min_vd = self.config.optimization.min_adaptive_view_distance.min(max_vd);

                        if snap.mspt_p95 > 35.0 && current_vd > min_vd {
                            let next_vd = current_vd - 1;
                            self.metrics.effective_view_distance.store(next_vd, Ordering::Relaxed);
                            warn!("Adaptive ViewDistance scaled down to {} (MSPT p95={:.2}ms)", next_vd, snap.mspt_p95);
                        } else if snap.mspt_p95 < 15.0 && current_vd < max_vd {
                            let next_vd = current_vd + 1;
                            self.metrics.effective_view_distance.store(next_vd, Ordering::Relaxed);
                            info!("Adaptive ViewDistance scaled up to {}", next_vd);
                        }
                    }

                    if tick_counter % (target_tps as u64 * 30) == 0 {
                        let online = self.online_players.load(Ordering::Relaxed);
                        let snap = self.metrics.snapshot(target_tps);
                        info!(
                            "Heartbeat | Tick #{} | Online: {} | TPS: {:.2} | MSPT: {:.2}ms",
                            tick_counter, online, snap.tps_10s, snap.mspt_avg
                        );
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        info!("Tick engine stopped at tick #{}", tick_counter);
                        break;
                    }
                }
            }
        }
    }
}
