use md5::{Digest, Md5};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("invalid username length: {0}")]
    InvalidUsernameLength(usize),
    #[error("invalid character in username: {0}")]
    InvalidUsernameChar(char),
}

#[derive(Debug, Clone)]
pub struct ProfileProperty {
    pub name: String,
    pub value: String,
    pub signature: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GameProfile {
    pub uuid: Uuid,
    pub username: String,
    pub properties: Vec<ProfileProperty>,
}

impl GameProfile {
    pub fn offline(username: &str) -> Result<Self, AuthError> {
        validate_username(username)?;
        let uuid = offline_player_uuid(username);
        Ok(Self {
            uuid,
            username: username.to_string(),
            properties: Vec::new(),
        })
    }
}

pub fn validate_username(username: &str) -> Result<(), AuthError> {
    let len = username.len();
    if !(1..=16).contains(&len) {
        return Err(AuthError::InvalidUsernameLength(len));
    }
    for ch in username.chars() {
        if !ch.is_ascii_alphanumeric() && ch != '_' {
            return Err(AuthError::InvalidUsernameChar(ch));
        }
    }
    Ok(())
}

pub fn offline_player_uuid(username: &str) -> Uuid {
    let input = format!("OfflinePlayer:{}", username);
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    let mut bytes: [u8; 16] = hasher.finalize().into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_offline_uuid_matches_notchian_algorithm() {
        let id = offline_player_uuid("Notch");
        assert_eq!(id.to_string(), "b50ad385-829d-3141-a216-7e7d7539ba7f");
    }

    #[test]
    fn test_username_validation() {
        assert!(validate_username("w1se_dev").is_ok());
        assert!(validate_username("").is_err());
        assert!(validate_username("bad name").is_err());
    }
}
