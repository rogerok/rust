use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// Пустой вход.
    Empty,
    /// Первый байт за пределами видимого ASCII (0x21..=0x7E).
    BadByte(u8),
}

#[derive(Debug)]
pub struct ProfileError {
    pub username: String,
    pub cause: DecodeError,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecodeError::BadByte(byte) => write!(f, "Bad byte {}", byte),
            DecodeError::Empty => write!(f, "Decode Error"),
        }
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.username)
    }
}

impl std::error::Error for DecodeError {}

impl std::error::Error for ProfileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}
pub fn decode_nickname(bytes: &[u8]) -> Result<String, DecodeError> {
    if bytes.is_empty() {
        return Err(DecodeError::Empty);
    }

    for &b in bytes {
        if !(0x21..=0x7E).contains(&b) {
            return Err(DecodeError::BadByte(b));
        }
    }

    Ok(String::from_utf8(bytes.to_vec()).expect("To be correct"))
}

pub fn load_profile(username: &str, bytes: &[u8]) -> Result<String, ProfileError> {
    decode_nickname(bytes).map_err(|cause| ProfileError {
        username: String::from(username),
        cause,
    })
}
