//! Error types for the hybrid signature layer.

use std::fmt;

#[derive(Debug)]
pub enum HybridError {
    BindingMismatch,
    ClassicalVerificationFailed,
    PqVerificationFailed,
    InvalidKeyLength,
    RotationFailed,
}

impl fmt::Display for HybridError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HybridError::BindingMismatch => write!(f, "hybrid binding mismatch"),
            HybridError::ClassicalVerificationFailed => write!(f, "classical signature verification failed"),
            HybridError::PqVerificationFailed => write!(f, "post-quantum signature verification failed"),
            HybridError::InvalidKeyLength => write!(f, "invalid key length"),
            HybridError::RotationFailed => write!(f, "key rotation verification failed"),
        }
    }
}

impl std::error::Error for HybridError {}
