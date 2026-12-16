use bytes::Bytes;
use dashmap::DashMap;
use parking_lot::RwLock;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;
use windy_authentication::GameProfile;

#[derive(Debug, Clone)]
pub struct OutboundPacket {
    pub id: i32,
    pub payload: Bytes,
}

#[derive(Debug, Clone, Copy)]
pub struct EntityTransform {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
}

impl Default for EntityTransform {
    fn default() -> Self {
        Self {
            x: 8.5,
            y: -59.0,
            z: 8.5,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PlayerEquipment {
    pub mainhand: i32,
    pub offhand: i32,
    pub boots: i32,
    pub leggings: i32,
    pub chestplate: i32,
    pub helmet: i32,
}

impl PlayerEquipment {
    pub fn as_slot_pairs(&self) -> [(u8, i32); 6] {
        [
            (0, self.mainhand),
            (1, self.offhand),
            (2, self.boots),
            (3, self.leggings),
            (4, self.chestplate),
            (5, self.helmet),
        ]
    }
}

pub struct ServerMetrics {
    tick_durations_us: RwLock<VecDeque<u64>>,
    pub total_ticks: AtomicU64,
    pub watchdog_warnings: AtomicU64,
    pub rate_limited_kicks: AtomicU64,
    pub effective_view_distance: AtomicU8,
}

impl ServerMetrics {
    pub fn new(initial_view_distance: u8) -> Self {
        Self {
            tick_durations_us: RwLock::new(VecDeque::with_capacity(1200)),
            total_ticks: AtomicU64::new(0),
            watchdog_warnings: AtomicU64::new(0),
            rate_limited_kicks: AtomicU64::new(0),
            effective_view_distance: AtomicU8::new(initial_view_distance),
        }
    }

    pub fn record_tick(&self, duration_us: u64) {
        self.total_ticks.fetch_add(1, Ordering::Relaxed);
        let mut history = self.tick_durations_us.write();
        if history.len() >= 1200 {
            history.pop_front();
        }
        history.push_back(duration_us);
    }

    pub fn snapshot(&self, target_tps: u32) -> MetricsSnapshot {
        let history = self.tick_durations_us.read();
        if history.is_empty() {
            let tps = target_tps as f64;
            return MetricsSnapshot {
                tps_1s: tps,
                tps_10s: tps,
                tps_60s: tps,
                mspt_avg: 0.0,
                mspt_p95: 0.0,
                mspt_max: 0.0,
                total_ticks: self.total_ticks.load(Ordering::Relaxed),
                watchdog_warnings: self.watchdog_warnings.load(Ordering::Relaxed),
                rate_limited_kicks: self.rate_limited_kicks.load(Ordering::Relaxed),
                effective_view_distance: self.effective_view_distance.load(Ordering::Relaxed),
            };
        }

        let target_interval_us = 1_000_000.0 / (target_tps.max(1) as f64);
        let calc_tps = |window: usize| -> f64 {
            let count = history.len().min(window);
            if count == 0 {
                return target_tps as f64;
            }
            let sum_us: u64 = history.iter().rev().take(count).sum();
            let avg_us = (sum_us as f64) / (count as f64);
            let effective_us = avg_us.max(target_interval_us);
            (1_000_000.0 / effective_us).min(target_tps as f64)
        };

        let mut sorted: Vec<u64> = history.iter().copied().collect();
        sorted.sort_unstable();
        let sum_all: u64 = sorted.iter().sum();
        let mspt_avg = (sum_all as f64 / sorted.len() as f64) / 1000.0;
        let p95_idx = ((sorted.len() as f64 * 0.95) as usize).min(sorted.len() - 1);
        let mspt_p95 = (sorted[p95_idx] as f64) / 1000.0;
        let mspt_max = (*sorted.last().unwrap_or(&0) as f64) / 1000.0;

        MetricsSnapshot {
            tps_1s: calc_tps(target_tps as usize),
            tps_10s: calc_tps((target_tps * 10) as usize),
            tps_60s: calc_tps((target_tps * 60) as usize),
            mspt_avg,
            mspt_p95,
            mspt_max,
            total_ticks: self.total_ticks.load(Ordering::Relaxed),
            watchdog_warnings: self.watchdog_warnings.load(Ordering::Relaxed),
            rate_limited_kicks: self.rate_limited_kicks.load(Ordering::Relaxed),
            effective_view_distance: self.effective_view_distance.load(Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MetricsSnapshot {
    pub tps_1s: f64,
    pub tps_10s: f64,
    pub tps_60s: f64,
    pub mspt_avg: f64,
    pub mspt_p95: f64,
    pub mspt_max: f64,
    pub total_ticks: u64,
    pub watchdog_warnings: u64,
    pub rate_limited_kicks: u64,
    pub effective_view_distance: u8,
}

pub struct PlayerSession {
    pub entity_id: i32,
    pub profile: GameProfile,
    pub transform: RwLock<EntityTransform>,
    pub equipment: RwLock<PlayerEquipment>,
    pub hotbar_items: RwLock<[i32; 9]>,
    pub held_slot: AtomicU8,
    pub gamemode: AtomicU8,
    pub sneaking: AtomicBool,
    pub sprinting: AtomicBool,
    pub fall_flying: AtomicBool,
    pub swimming: AtomicBool,
    pub ping_ms: AtomicU32,
    pub last_keep_alive_id: AtomicI64,
    pub kick_flag: AtomicBool,
    pub tx: mpsc::UnboundedSender<OutboundPacket>,
}

impl PlayerSession {
    pub fn send(&self, id: i32, payload: Bytes) {
        let _ = self.tx.send(OutboundPacket { id, payload });
    }

    pub fn get_held_slot(&self) -> u8 {
        self.held_slot.load(Ordering::Relaxed)
    }

    pub fn set_held_slot(&self, slot: u8) {
        let clamped = slot.min(8);
        self.held_slot.store(clamped, Ordering::Relaxed);
        let item = self.hotbar_items.read()[clamped as usize];
        self.equipment.write().mainhand = item;
    }

    pub fn get_gamemode(&self) -> u8 {
        self.gamemode.load(Ordering::Relaxed)
    }

    pub fn set_gamemode(&self, mode: u8) {
        self.gamemode.store(mode, Ordering::Relaxed);
    }

    pub fn is_spectator(&self) -> bool {
        self.get_gamemode() == 3
    }

    pub fn entity_flags(&self) -> u8 {
        let mut flags = 0u8;
        if self.sneaking.load(Ordering::Relaxed) {
            flags |= 0x02;
        }
        if self.sprinting.load(Ordering::Relaxed) {
            flags |= 0x08;
        }
        if self.swimming.load(Ordering::Relaxed) {
            flags |= 0x10;
        }
        if self.is_spectator() {
            flags |= 0x20;
        }
        if self.fall_flying.load(Ordering::Relaxed) {
            flags |= 0x80;
        }
        flags
    }

    pub fn entity_pose(&self) -> i32 {
        if self.fall_flying.load(Ordering::Relaxed) {
            1
        } else if self.swimming.load(Ordering::Relaxed) {
            3
        } else if self.sneaking.load(Ordering::Relaxed) {
            5
        } else {
            0
        }
    }
}

pub struct PlayerRegistry {
    players: DashMap<i32, Arc<PlayerSession>>,
}

impl Default for PlayerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerRegistry {
    pub fn new() -> Self {
        Self {
            players: DashMap::new(),
        }
    }

    pub fn insert(&self, session: Arc<PlayerSession>) {
        self.players.insert(session.entity_id, session);
    }

    pub fn remove(&self, entity_id: i32) -> Option<Arc<PlayerSession>> {
        self.players.remove(&entity_id).map(|(_, s)| s)
    }

    pub fn get(&self, entity_id: i32) -> Option<Arc<PlayerSession>> {
        self.players.get(&entity_id).map(|s| Arc::clone(&s))
    }

    pub fn find_by_name(&self, name: &str) -> Option<Arc<PlayerSession>> {
        self.players
            .iter()
            .find(|entry| entry.value().profile.username.eq_ignore_ascii_case(name))
            .map(|entry| Arc::clone(entry.value()))
    }

    pub fn all(&self) -> Vec<Arc<PlayerSession>> {
        self.players
            .iter()
            .map(|entry| Arc::clone(entry.value()))
            .collect()
    }

    pub fn broadcast_except(&self, excluded_entity_id: i32, packet_id: i32, payload: Bytes) {
        for entry in self.players.iter() {
            if *entry.key() != excluded_entity_id {
                entry.value().send(packet_id, payload.clone());
            }
        }
    }

    pub fn broadcast_all(&self, packet_id: i32, payload: Bytes) {
        for entry in self.players.iter() {
            entry.value().send(packet_id, payload.clone());
        }
    }

    pub fn count(&self) -> usize {
        self.players.len()
    }
}
