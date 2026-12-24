#![allow(deprecated)]
#[macro_use]
pub mod accounts;

use thiserror::Error;

#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ParseError {
    #[error("payload too short: got {0} bytes")]
    TooShort(usize),
    #[error("unknown discriminator {0:?}")]
    Unknown([u8; 8]),
    #[error("unknown anchor discriminator {0:?}")]
    AnchorUnknown([u8; 8]),
    #[error("unknown Raydium discriminator {0:?}")]
    RaydiumUnknown(u8),
    #[error("unknown Pump.fun discriminator {0:?}")]
    PumpFunUnknown([u8; 8]),
    #[error("unknown SPL discriminator {0}")]
    SplUnknown(u8),
    #[error("unknown one-byte discriminator {0}")]
    ByteUnknown(u8),
    #[error("invalid payload length: expected {expected} bytes, got {got}")]
    InvalidLength { expected: usize, got: usize },
    #[error("unknown Token Metadata discriminator {0}")]
    TokenMetadataUnknown(u8),
    #[error("unknown Token Metadata V1 sub-discriminator {0}")]
    TokenMetadataSubdiscriminatorUnknown(u8),
    #[error("Borsh decode error: {0}")]
    Decode(#[from] borsh::io::Error),
}
