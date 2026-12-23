//! SPL-only `CreatePool`, before CLMM added the bitmap and per-mint token programs.
//! The payload alone overlaps both a truncated and a complete modern instruction.
//! Keep the historical reader separate and check the resolved account layout too.
//!
//! Raydium CLMM, `programs/amm/src/instructions/create_pool.rs` and
//! `libraries/tick_math.rs` at b8f7ed9ea43fd2d8912d09e10b627b5d813fb1ae
//! and e0e749bef055756fb44d8803ed34068d4fe042fd.
use super::{events::PoolCreatedEvent, instructions::CREATE_POOL, PROGRAM_ID};
use crate::spl::token;
use solana_program::{pubkey::Pubkey, sysvar::rent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatePool {
    pub pool_creator: Pubkey,
    pub amm_config: Pubkey,
    pub pool_state: Pubkey,
    pub token_mint_0: Pubkey,
    pub token_mint_1: Pubkey,
    pub token_vault_0: Pubkey,
    pub token_vault_1: Pubkey,
    pub observation_state: Pubkey,
    pub token_program: Pubkey,
    pub sqrt_price_x64: u128,
    /// Absent in the original layout. Only zero has been qualified in the next layout.
    pub open_time: Option<u64>,
}

fn address(seeds: &[&[u8]]) -> Option<Pubkey> {
    Pubkey::try_find_program_address(seeds, &Pubkey::new_from_array(PROGRAM_ID)).map(|(key, _)| key)
}

/// Identify the eleven-account constructor. Require a successful CLMM invocation,
/// matching direct event, signer and vault evidence in the calling transaction.
pub fn create_pool(data: &[u8], keys: &[Pubkey]) -> Option<CreatePool> {
    let [creator, config, pool, mint_0, mint_1, vault_0, vault_1, observation, token_program, system, rent] = *keys else {
        return None;
    };
    let payload = data.strip_prefix(&CREATE_POOL)?;
    let open_time = match payload.len() {
        16 => None,
        24 if payload[16..] == [0; 8] => Some(0),
        _ => return None,
    };
    let sqrt_price_x64 = u128::from_le_bytes(payload[..16].try_into().ok()?);
    // Both historical revisions enforce these half-open bounds in get_tick_at_sqrt_price.
    if !(3_939_943_522_091..86_367_321_006_760_116_002_434_269).contains(&sqrt_price_x64)
        || token_program.to_bytes() != token::PROGRAM_ID
        || system != Pubkey::default()
        || rent != rent::ID
        || mint_0 >= mint_1
        || keys.iter().enumerate().any(|(i, key)| keys[..i].contains(key))
        || pool != address(&[b"pool", config.as_ref(), mint_0.as_ref(), mint_1.as_ref()])?
        || vault_0 != address(&[b"pool_vault", pool.as_ref(), mint_0.as_ref()])?
        || vault_1 != address(&[b"pool_vault", pool.as_ref(), mint_1.as_ref()])?
    {
        return None;
    }
    Some(CreatePool {
        pool_creator: creator,
        amm_config: config,
        pool_state: pool,
        token_mint_0: mint_0,
        token_mint_1: mint_1,
        token_vault_0: vault_0,
        token_vault_1: vault_1,
        observation_state: observation,
        token_program,
        sqrt_price_x64,
        open_time,
    })
}

impl CreatePool {
    /// Bind all shared instruction/event fields. The caller must verify event origin.
    pub fn matches_event(&self, event: &PoolCreatedEvent) -> bool {
        event.pool_state == self.pool_state
            && event.token_mint_0 == self.token_mint_0
            && event.token_mint_1 == self.token_mint_1
            && event.token_vault_0 == self.token_vault_0
            && event.token_vault_1 == self.token_vault_1
            && event.sqrt_price_x64 == self.sqrt_price_x64
            && event.tick_spacing > 0
            && (-307_200..307_200).contains(&event.tick)
    }
}
