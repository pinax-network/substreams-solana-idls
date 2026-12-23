//! Historical SOL-quoted curve creations. A short instruction can also be
//! a truncated modern one. Require the complete event from the same invocation
//! and the matching account layout. Ordinary instruction decoding is unchanged.
use super::{
    events::CREATE,
    instructions::{CREATE_INSTRUCTION, CREATE_V2},
    PROGRAM_ID,
};
use crate::spl::{token, token_2022};
use substreams_solana_macro::b58;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoricalCreation {
    pub mint: [u8; 32],
    pub curve: [u8; 32],
    pub vault: [u8; 32],
    pub user: [u8; 32],
    pub token_program: [u8; 32],
    pub requires_event_cpi: bool,
    layout: Layout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    Legacy,
    V2,
    V2Extended,
}

impl HistoricalCreation {
    /// Distinguish historical layouts using the System Program's CreateAccount space.
    pub fn accepts_curve_space(&self, space: u64) -> bool {
        matches!((self.layout, space), (Layout::Legacy, 49) | (Layout::V2, 83) | (Layout::V2Extended, 166 | 206))
    }
}

pub const EVENT_AUTHORITY: [u8; 32] = b58!("Ce6TQqeHC9p8KetsN6JsjHK7UTZk7nasjjnr7XxXp9F1");
pub const ASSOCIATED_TOKEN_PROGRAM: [u8; 32] = b58!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const MINT_AUTHORITY: [u8; 32] = b58!("TSLvdd1pWpHVjahSpsvCXUbgwsL3JAcvokwaKt1eokM");
const GLOBAL: [u8; 32] = b58!("4wTV1YmiEkRvAtNtsSGPtUrqRYQMe5SKy2uB4Jjaxnjf");
const METADATA: [u8; 32] = b58!("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");
const RENT: [u8; 32] = b58!("SysvarRent111111111111111111111111111111111");
const MAYHEM: [u8; 32] = b58!("MAyhSmzXzV1pTf7LsNkrNwkWKTo4ougAJ1PPg47MD4e");
const MAYHEM_GLOBAL: [u8; 32] = b58!("13ec7XdrjF3h3YcqBTFDSReRcUFwbCnJaAQspM4j6DDJ");
const SOL_VAULT: [u8; 32] = b58!("BwWK17cbHxwWBKZkUYvzxLcNQ1YVyaFezduWbtm2de6s");

/// Walk three Borsh strings without allocating from untrusted length fields.
fn after_metadata(mut bytes: &[u8]) -> Option<&[u8]> {
    for _ in 0..3 {
        let (prefix, rest) = bytes.split_at_checked(4)?;
        let len = u32::from_le_bytes(prefix.try_into().ok()?) as usize;
        let (name, tail) = rest.split_at_checked(len)?;
        std::str::from_utf8(name).ok()?;
        bytes = tail;
    }
    Some(bytes)
}

/// Match a CreateEvent log (including its discriminator) with the exact
/// historical instruction and resolved accounts. Callers verify the emitter,
/// successful execution, signers, allocation and any required event self-CPI.
pub fn match_create(instruction: &[u8], log: &[u8], accounts: &[&[u8]]) -> Option<HistoricalCreation> {
    let (disc, payload) = instruction.split_at_checked(8)?;
    if disc != CREATE_INSTRUCTION && disc != CREATE_V2 {
        return None;
    }
    let event = log.strip_prefix(&CREATE)?;
    let args = after_metadata(payload)?;
    let tail = event.strip_prefix(&payload[..payload.len() - args.len()])?;
    if !matches!(accounts.len(), 12 | 14 | 16) || accounts.iter().any(|key| key.len() != 32) {
        return None;
    }
    if accounts[1] != MINT_AUTHORITY || accounts[4] != GLOBAL {
        return None;
    }
    let requires_event_cpi = accounts.len() > 12;
    if requires_event_cpi && (accounts[accounts.len() - 2] != EVENT_AUTHORITY || accounts[accounts.len() - 1] != PROGRAM_ID) {
        return None;
    }
    let (layout, token_program, user) = if disc == CREATE_INSTRUCTION && args.is_empty() && tail.len() == 96 {
        if !matches!(accounts.len(), 12 | 14) || accounts[5] != METADATA || accounts[8..12] != [[0; 32], token::PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM, RENT] {
            return None;
        }
        (Layout::Legacy, token::PROGRAM_ID, accounts[7])
    } else if disc == CREATE_V2 && args.len() == 33 && args[32] == 0 && matches!(tail.len(), 202 | 252) {
        if accounts.len() != 16 || accounts[6..12] != [[0; 32], token_2022::PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM, MAYHEM, MAYHEM_GLOBAL, SOL_VAULT] {
            return None;
        }
        // The 33-byte suffix predates the cashback field. Match the creator,
        // Token-2022 program, both disabled flags and native SOL quote extension.
        if tail[96..128] != args[..32] || tail[168..200] != token_2022::PROGRAM_ID || tail[200..202] != [0; 2] {
            return None;
        }
        let layout = if tail.len() == 252 {
            if tail[202..234] != [0; 32] || tail[234..242] != tail[144..152] || tail[242..] != [0; 10] {
                return None;
            }
            Layout::V2Extended
        } else {
            Layout::V2
        };
        (layout, token_2022::PROGRAM_ID, accounts[5])
    } else {
        return None;
    };
    if accounts[0] != &tail[..32] || accounts[2] != &tail[32..64] || user != &tail[64..96] || user == accounts[0] {
        return None;
    }
    Some(HistoricalCreation {
        mint: accounts[0].try_into().ok()?,
        curve: accounts[2].try_into().ok()?,
        vault: accounts[3].try_into().ok()?,
        user: user.try_into().ok()?,
        token_program,
        requires_event_cpi,
        layout,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const METADATA_BYTES: [u8; 13] = [1, 0, 0, 0, b'A', 0, 0, 0, 0, 0, 0, 0, 0];

    fn resolve(instruction: &[u8], log: &[u8], accounts: &[[u8; 32]]) -> Option<HistoricalCreation> {
        match_create(instruction, log, &accounts.iter().map(|a| a.as_slice()).collect::<Vec<_>>())
    }

    fn log_prefix() -> Vec<u8> {
        [CREATE.as_slice(), &METADATA_BYTES, &[1; 32], &[2; 32], &[3; 32]].concat()
    }

    #[test]
    fn historical_create_requires_exact_metadata_and_account_layout() {
        let accounts = [
            [1; 32],
            MINT_AUTHORITY,
            [2; 32],
            [4; 32],
            GLOBAL,
            METADATA,
            [5; 32],
            [3; 32],
            [0; 32],
            token::PROGRAM_ID,
            ASSOCIATED_TOKEN_PROGRAM,
            RENT,
            EVENT_AUTHORITY,
            PROGRAM_ID,
        ];
        let mut ix = [CREATE_INSTRUCTION.as_slice(), &METADATA_BYTES].concat();
        let mut log = log_prefix();
        assert!(super::super::instructions::unpack(&ix).is_err());
        let old = resolve(&ix, &log, &accounts[..12]).unwrap();
        assert!(!old.requires_event_cpi);
        assert!(old.accepts_curve_space(49));
        assert!(!old.accepts_curve_space(81));
        assert!(resolve(&ix, &log, &accounts).unwrap().requires_event_cpi);
        assert!(resolve(&ix, &log, &accounts[..13]).is_none());
        log[12] ^= 1;
        assert!(resolve(&ix, &log, &accounts).is_none());
        ix[8..12].fill(255);
        assert!(resolve(&ix, &log, &accounts).is_none());
    }

    #[test]
    fn v2_requires_creator_program_quote_flags_and_exact_lengths() {
        let mut accounts = [
            [1; 32],
            MINT_AUTHORITY,
            [2; 32],
            [4; 32],
            GLOBAL,
            [3; 32],
            [0; 32],
            token_2022::PROGRAM_ID,
            ASSOCIATED_TOKEN_PROGRAM,
            MAYHEM,
            MAYHEM_GLOBAL,
            SOL_VAULT,
            [6; 32],
            [7; 32],
            EVENT_AUTHORITY,
            PROGRAM_ID,
        ];
        let mut ix = [CREATE_V2.as_slice(), &METADATA_BYTES, &[5; 32], &[0]].concat();
        let mut log = [log_prefix().as_slice(), &[5; 32], &[0; 40], &token_2022::PROGRAM_ID, &[0; 2]].concat();
        assert!(super::super::instructions::unpack(&ix).is_err());
        assert!(resolve(&ix, &log, &accounts).unwrap().accepts_curve_space(83));
        log.extend([0; 50]);
        let result = resolve(&ix, &log, &accounts).unwrap();
        assert_eq!(result.vault, [4; 32]);
        assert!(result.accepts_curve_space(166) && result.accepts_curve_space(206));
        for offset in [0, 32, 64, 96, 168, 200, 201, 202, 234, 242, 251] {
            let mut changed = log.clone();
            changed[8 + METADATA_BYTES.len() + offset] ^= 1;
            assert!(resolve(&ix, &changed, &accounts).is_none());
        }
        for end in 0..ix.len() {
            assert!(resolve(&ix[..end], &log, &accounts).is_none());
        }
        accounts[7] = token::PROGRAM_ID;
        assert!(resolve(&ix, &log, &accounts).is_none());
        accounts[7] = token_2022::PROGRAM_ID;
        ix.push(0);
        assert!(resolve(&ix, &log, &accounts).is_none());
        ix.push(1);
        assert!(resolve(&ix, &log, &accounts).is_none());
    }
}
