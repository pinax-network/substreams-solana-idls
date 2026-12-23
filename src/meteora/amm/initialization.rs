//! Ordered pool identities for Dynamic AMM v1 initializers.
//!
//! Historical layouts follow MeteoraAg/damm-v1-sdk's `ts-client/src/amm/idl.ts`
//! at fdea01f (Initialize), a8dabba (permissioned and permissionless) and
//! 3ce7d6e (LP metadata). Validate the program tail before interpreting
//! accounts. Two 25-account permissioned layouts have different custody roles.

use super::{
    accounts,
    instructions::{self, AmmInstruction, CurveType, Depeg, DepegType, InitializePermissionlessPoolInstruction, TokenMultiplier},
    PROGRAM_ID,
};
use borsh::BorshDeserialize;
use solana_program::{pubkey, pubkey::Pubkey, sysvar::rent};
use substreams_solana::block_view::InstructionView;

const INITIALIZE: [u8; 8] = [175, 175, 109, 31, 13, 152, 155, 237];
const VAULT: Pubkey = pubkey!("24Uqj9JCLxUeoC3hGfh5W3s9FM9uCHDS2SG3LYwBpyTi");
const TOKEN: Pubkey = Pubkey::new_from_array(crate::spl::token::PROGRAM_ID);
const ATA: Pubkey = pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const METADATA: Pubkey = pubkey!("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");
const SYSTEM: Pubkey = Pubkey::new_from_array([0; 32]);

/// Fields carried by the initialization itself. A permissioned pool can
/// initialize without depositing tokens. Its LP receipt accounts and vault
/// state accounts must never substitute for the absent token accounts.
#[derive(Debug, PartialEq, Eq)]
pub struct PoolInitialization {
    pub pool: Pubkey,
    pub token_a_mint: Pubkey,
    pub token_b_mint: Pubkey,
    pub a_token_vault: Option<Pubkey>,
    pub b_token_vault: Option<Pubkey>,
    pub token_program: Pubkey,
}

// Initialize had three trailing u64s (amount A, amount B, invariant D).
// The first stable curve predates last_amp_updated_timestamp.
fn original_initialize(payload: &[u8]) -> Option<()> {
    let (a, b, invariant) = if payload.len() == 67 && payload.first() == Some(&1) {
        let (_, _, depeg, a, b, invariant) = <(u64, TokenMultiplier, Depeg, u64, u64, u64)>::try_from_slice(&payload[1..]).ok()?;
        if matches!(depeg.depeg_type, DepegType::SplStake) {
            return None;
        }
        (a, b, invariant)
    } else {
        let (_, a, b, invariant) = <(CurveType, u64, u64, u64)>::try_from_slice(payload).ok()?;
        (a, b, invariant)
    };
    (a > 0 && b > 0 && invariant > 0).then_some(())
}

fn needs_stake_account(curve: &CurveType) -> bool {
    matches!(
        curve,
        CurveType::Stable {
            depeg: Depeg {
                depeg_type: DepegType::SplStake,
                ..
            },
            ..
        }
    )
}

/// Decode initializer arguments and resolved accounts. Transaction success
/// and invocation ancestry must be verified separately by the caller.
pub fn decode(ix: &InstructionView<'_>) -> Option<PoolInitialization> {
    if ix.program_id().0.as_slice() != PROGRAM_ID {
        return None;
    }
    let (selector, payload) = ix.data().split_first_chunk::<8>()?;
    let historical = *selector == INITIALIZE;
    let permissioned_deposit = *selector == instructions::INITIALIZE_PERMISSIONED_POOL && payload.len() == 67;
    let parsed = if historical || permissioned_deposit {
        None
    } else {
        Some(instructions::unpack(ix.data()).ok()?)
    };
    let keys = ix.accounts();
    let key = |i: usize| Pubkey::try_from(keys.get(i)?.0.as_slice()).ok();
    let tail = |i: usize, programs: &[Pubkey]| programs.iter().enumerate().all(|(n, p)| key(i + n) == Some(*p));
    let pre_metadata = |i| tail(i, &[rent::ID, VAULT, TOKEN, ATA, SYSTEM]);
    let metadata = |i| key(i) == Some(rent::ID) && tail(i + 2, &[METADATA, VAULT, TOKEN, ATA, SYSTEM]);
    let count = keys.len();
    let old_accounts = |deposit: bool| {
        Some(PoolInitialization {
            pool: key(0)?,
            token_a_mint: key(2)?,
            token_b_mint: key(3)?,
            a_token_vault: if deposit { Some(key(6)?) } else { None },
            b_token_vault: if deposit { Some(key(7)?) } else { None },
            token_program: TOKEN,
        })
    };

    if historical {
        original_initialize(payload)?;
        if count == 23 && tail(19, &[rent::ID, VAULT, TOKEN, SYSTEM]) {
            return old_accounts(true);
        }
        return None;
    }
    if permissioned_deposit {
        // The early permissioned deposit has the same curve and two u64
        // amounts as the permissionless initializer, followed by a stake account.
        let args = InitializePermissionlessPoolInstruction::try_from_slice(payload).ok()?;
        if count == 25 && pre_metadata(19) && needs_stake_account(&args.curve_type) && args.token_a_amount > 0 && args.token_b_amount > 0 {
            return old_accounts(true);
        }
        return None;
    }

    macro_rules! with_deposit {
        ($reader:ident) => {{
            let a = accounts::$reader(ix).ok()?;
            Some(PoolInitialization {
                pool: a.pool,
                token_a_mint: a.token_a_mint,
                token_b_mint: a.token_b_mint,
                a_token_vault: Some(a.a_token_vault),
                b_token_vault: Some(a.b_token_vault),
                token_program: a.token_program,
            })
        }};
    }
    match parsed? {
        AmmInstruction::InitializePermissionedPool(args) => {
            let extra = usize::from(needs_stake_account(&args.curve_type));
            if count == 22 + extra && pre_metadata(17) {
                return old_accounts(false);
            }
            if count != 24 + extra || !metadata(17) {
                return None;
            }
            let a = accounts::get_initialize_permissioned_pool_accounts(ix).ok()?;
            Some(PoolInitialization {
                pool: a.pool,
                token_a_mint: a.token_a_mint,
                token_b_mint: a.token_b_mint,
                a_token_vault: None,
                b_token_vault: None,
                token_program: a.token_program,
            })
        }
        AmmInstruction::InitializePermissionlessPool(_) | AmmInstruction::InitializePermissionlessPoolWithFeeTier(_) if count == 24 && pre_metadata(19) => {
            old_accounts(true)
        }
        AmmInstruction::InitializePermissionlessPool(_) if count == 26 && metadata(19) => with_deposit!(get_initialize_permissionless_pool_accounts),
        AmmInstruction::InitializePermissionlessPoolWithFeeTier(_) if count == 26 && metadata(19) => {
            with_deposit!(get_initialize_permissionless_pool_with_fee_tier_accounts)
        }
        AmmInstruction::InitializePermissionlessConstantProductPoolWithConfig(_) if count == 26 && metadata(19) => {
            with_deposit!(get_initialize_permissionless_constant_product_pool_with_config_accounts)
        }
        AmmInstruction::InitializePermissionlessConstantProductPoolWithConfig2(_) if count == 26 && metadata(19) => {
            with_deposit!(get_initialize_permissionless_constant_product_pool_with_config2_accounts)
        }
        AmmInstruction::InitializeCustomizablePermissionlessConstantProductPool(_) if count == 25 && metadata(18) => {
            with_deposit!(get_initialize_customizable_permissionless_constant_product_pool_accounts)
        }
        _ => None,
    }
}
