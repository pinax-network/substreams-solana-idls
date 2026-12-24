pub mod accounts;
pub mod events;
pub mod instructions;
pub mod types;

use substreams_solana_macro::b58;

/// Named toro protocol program. Residual accounts remain after close.
///
/// https://solscan.io/account/toroWtvp7DNVwSBp3RiYf3g8yydrmRUgmmvfHkwBbqG
pub const NAMED_PROGRAM_ID: [u8; 32] = b58!("toroWtvp7DNVwSBp3RiYf3g8yydrmRUgmmvfHkwBbqG");

/// Live toro protocol successor. New launches use this program ID and the same layout.
///
/// https://solscan.io/account/62sN5ruWpmEssLxmfwgvEPpsE9oAcUAhJgtWeDdNahHP
pub const LIVE_PROGRAM_ID: [u8; 32] = b58!("62sN5ruWpmEssLxmfwgvEPpsE9oAcUAhJgtWeDdNahHP");
