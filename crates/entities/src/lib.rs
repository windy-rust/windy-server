use bytes::Bytes;
use dashmap::DashMap;
use parking_lot::RwLock;
use std::sync::atomic::{AtomicU8, Ordering};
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

pub struct PlayerSession {
    pub entity_id: i32,
    pub profile: GameProfile,
    pub transform: RwLock<EntityTransform>,
    pub held_slot: AtomicU8,
    pub gamemode: AtomicU8,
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
        self.held_slot.store(slot, Ordering::Relaxed);
    }

    pub fn get_gamemode(&self) -> u8 {
        self.gamemode.load(Ordering::Relaxed)
    }

    pub fn set_gamemode(&self, mode: u8) {
        self.gamemode.store(mode, Ordering::Relaxed);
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
