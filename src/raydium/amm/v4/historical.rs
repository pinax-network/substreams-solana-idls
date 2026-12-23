//! Early AMM v4 Initialize layouts, separate from modern Borsh decoding.
//! A two-byte prefix alone cannot distinguish a historical initializer from a
//! truncated instruction. Also require the transaction evidence described below.
use super::instructions::{INITIALIZE, INITIALIZE2};
use crate::{serum, spl::token};
use solana_program::{pubkey::Pubkey, sysvar::rent};
use substreams_solana_macro::b58;

pub const AUTHORITY: Pubkey = Pubkey::new_from_array(b58!("5Q544fKrFoe6tsEbD7S8EmxGTJYAKtTVhAW5Q5pge4j1"));
pub const MSRM: Pubkey = Pubkey::new_from_array(b58!("MSRMcoVyrFxnSgo5uXwone5SKcGhT1KEJMFEkMEWf9L"));
const NONCE: u8 = 254;
const TOKEN: Pubkey = Pubkey::new_from_array(token::PROGRAM_ID);
const SERUM: Pubkey = Pubkey::new_from_array(serum::PROGRAM_ID);

/// The first two layouts finish initialization in a separate outer call.
/// Later calls open Serum orders inline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    Signed { parameters: [u64; 5] },
    Paired { payer: Pubkey },
    Inline { payer: Pubkey, target: Pubkey, discount: Option<Pubkey> },
}

#[derive(Debug, PartialEq, Eq)]
pub struct Initialize {
    pub layout: Layout,
    pub pool: Pubkey,
    pub orders: Pubkey,
    pub lp_mint: Pubkey,
    /// Coin then PC, independent of swap direction.
    pub mints: [Pubkey; 2],
    pub vaults: [Pubkey; 2],
    pub withdraw_queue: Pubkey,
    pub lp_destination: Pubkey,
    pub temporary_lp: Pubkey,
    pub market: Pubkey,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Setup {
    pub target: Pubkey,
    pub market_vaults: [Pubkey; 2],
    pub request_queue: Pubkey,
    pub event_queue: Pubkey,
    pub bids: Pubkey,
    pub asks: Pubkey,
    pub discount: Option<Pubkey>,
}

fn distinct(keys: &[Pubkey]) -> bool {
    keys.iter().enumerate().all(|(i, key)| !keys[..i].contains(key))
}

/// Dispatch only. The caller must check program identity.
pub fn is_initialize(data: &[u8]) -> bool {
    matches!(data.len(), 2 | 108) && data.starts_with(&[INITIALIZE, NONCE])
}

/// Validate both the payload and resolved account order. This returns no
/// execution proof. Require an original AMM v4 invocation, successful setup
/// where applicable, funding or pool co-signature, LP issuance and balances.
pub fn initialize(data: &[u8], keys: &[Pubkey]) -> Option<Initialize> {
    if !is_initialize(data) || keys.first()? != &TOKEN {
        return None;
    }
    let (layout, pool_index, destination) = match (data, keys.len()) {
        ([INITIALIZE, NONCE, 10, 1, payload @ ..], 14) => {
            // Slots 70693307 and 71432309. Only the two observed sets of
            // parameters, including the full fee schedule, are understood.
            let mut fields = [0u64; 13];
            for (value, bytes) in fields.iter_mut().zip(payload.chunks_exact(8)) {
                *value = u64::from_le_bytes(bytes.try_into().ok()?);
            }
            let parameters: [u64; 5] = fields[..5].try_into().ok()?;
            if !matches!(
                parameters,
                [100_000, 5_000, 1, 1_000_000_000, 1_000_000] | [100_000_000, 5_000_000, 1, 1_000_000_000, 1_000_000_000]
            ) || fields[5..] != [5, 10_000, 25, 10_000, 33, 100, 3, 1_000]
            {
                return None;
            }
            (Layout::Signed { parameters }, 1, 10)
        }
        ([INITIALIZE, NONCE], 17..=19) if keys[1] == Pubkey::default() && keys[2] == rent::ID => {
            if keys.len() == 17 {
                (Layout::Paired { payer: keys[16] }, 3, 12)
            } else {
                (
                    Layout::Inline {
                        payer: keys[17],
                        target: keys[12],
                        discount: keys.get(18).copied(),
                    },
                    3,
                    13,
                )
            }
        }
        _ => return None,
    };
    if keys[pool_index + 1] != AUTHORITY || keys[destination + 2] != SERUM || !distinct(keys) {
        return None;
    }
    let a = &keys[pool_index..];
    Some(Initialize {
        layout,
        pool: a[0],
        orders: a[2],
        lp_mint: a[3],
        mints: [a[4], a[5]],
        vaults: [a[6], a[7]],
        withdraw_queue: a[8],
        lp_destination: keys[destination],
        temporary_lp: keys[destination + 1],
        market: keys[destination + 3],
    })
}

impl Initialize {
    /// Bind the paired order setup to this pool. Its short discriminator 1
    /// is unrelated to the current 26-byte Initialize2 instruction.
    pub fn setup(&self, data: &[u8], keys: &[Pubkey]) -> Option<Setup> {
        if !matches!(
            (self.layout, data, keys.len()),
            (Layout::Signed { .. }, [INITIALIZE2, NONCE], 16) | (Layout::Paired { .. }, [INITIALIZE2, 0], 16) | (Layout::Paired { .. }, [INITIALIZE2], 17)
        ) || keys[..7] != [TOKEN, rent::ID, self.pool, AUTHORITY, self.orders, self.vaults[0], self.vaults[1]]
            || keys[8..10] != [SERUM, self.market]
            || !distinct(keys)
        {
            return None;
        }
        Some(Setup {
            target: keys[7],
            market_vaults: [keys[10], keys[11]],
            request_queue: keys[12],
            event_queue: keys[13],
            bids: keys[14],
            asks: keys[15],
            discount: keys.get(16).copied(),
        })
    }
}

/// PC amount for the paired setup's version-0 Serum bid and cancellation.
/// The captured probe orders bid for one lot at price one. The high half
/// of the cancelled order ID must agree with that bid price.
pub fn setup_bid(order: &[u8], cancel: &[u8]) -> Option<u64> {
    if order.len() != 51
        || cancel.len() != 25
        || order.strip_prefix(&[0])?[..4] != serum::instructions::NEW_ORDER_V3
        || cancel.strip_prefix(&[0])?[..4] != serum::instructions::CANCEL_ORDER_V2
        || order[5..9] != [0; 4]
        || cancel[5..9] != [0; 4]
        || order[9..17] != 1u64.to_le_bytes()
        || order[17..25] != 1u64.to_le_bytes()
        || order[9..17] != cancel[17..25]
    {
        return None;
    }
    let amount = u64::from_le_bytes(order[25..33].try_into().ok()?);
    (amount != 0).then_some(amount)
}

/// Inline setup uses Serum v0 InitOpenOrders with no arguments.
pub fn is_open_orders(data: &[u8]) -> bool {
    data.strip_prefix(&[0]) == Some(serum::instructions::INIT_OPEN_ORDERS.as_slice())
}
