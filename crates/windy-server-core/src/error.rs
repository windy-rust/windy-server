use std::fmt::Display;
use tracing::Level;
use windy_server_inventory::InventoryError;
use windy_server_protocol::ser::ReadingError;
use windy_server_world::data::player_data::PlayerDataError;

use crate::log_at_level;

pub trait WindyServerError: Send + std::error::Error + Display {
    fn is_kick(&self) -> bool;

    fn log(&self) {
        log_at_level!(self.severity(), "{self}");
    }

    fn severity(&self) -> Level;

    fn client_kick_reason(&self) -> Option<String>;
}

impl<ErrorType: WindyServerError + 'static> From<ErrorType> for Box<dyn WindyServerError> {
    fn from(error: ErrorType) -> Self {
        Box::new(error)
    }
}
impl WindyServerError for InventoryError {
    fn is_kick(&self) -> bool {
        use InventoryError::{
            ClosedContainerInteract, InvalidPacket, InvalidSlot, LockError,
            MultiplePlayersDragging, OutOfOrderDragging, PermissionError,
        };
        match self {
            InvalidSlot | ClosedContainerInteract(..) | InvalidPacket | PermissionError => true,
            LockError | OutOfOrderDragging | MultiplePlayersDragging => false,
        }
    }
    fn severity(&self) -> Level {
        use InventoryError::{
            ClosedContainerInteract, InvalidPacket, InvalidSlot, LockError,
            MultiplePlayersDragging, OutOfOrderDragging, PermissionError,
        };
        match self {
            LockError
            | InvalidSlot
            | ClosedContainerInteract(..)
            | InvalidPacket
            | PermissionError => Level::ERROR,
            OutOfOrderDragging => Level::INFO,
            MultiplePlayersDragging => Level::WARN,
        }
    }

    fn client_kick_reason(&self) -> Option<String> {
        None
    }
}

impl WindyServerError for ReadingError {
    fn is_kick(&self) -> bool {
        true
    }

    fn severity(&self) -> Level {
        Level::ERROR
    }

    fn client_kick_reason(&self) -> Option<String> {
        None
    }
}

impl WindyServerError for PlayerDataError {
    fn is_kick(&self) -> bool {
        false
    }

    fn severity(&self) -> Level {
        Level::WARN
    }

    fn client_kick_reason(&self) -> Option<String> {
        match self {
            Self::Io(err) => Some(format!("Failed to load player data: {err}")),
            Self::Nbt(err) => Some(format!("Failed to parse player data: {err}")),
        }
    }
}
