//! DLMM pool initializers outside the current IDL. Bind every shape to its
//! LbPairCreate self-CPI. Ordinary instruction and swap decoding stay strict.
//! PDA recipes follow MeteoraAg/dlmm-sdk at 3a8ffd8, helpers/derive.ts.

use super::{
    anchor_cpi_event::unpack_lb_pair_create,
    instructions::{
        CustomizableParams, InitializeLbPairInstruction, INITIALIZE_CUSTOMIZABLE_PERMISSIONLESS_LB_PAIR2, INITIALIZE_LB_PAIR, INITIALIZE_PERMISSION_LB_PAIR,
    },
    PROGRAM_ID,
};
use crate::spl::{token, token_2022};
use borsh::BorshDeserialize;
use solana_program::{pubkey, pubkey::Pubkey, sysvar::rent};
use substreams_solana::block_view::InstructionView;

const DLMM: Pubkey = Pubkey::new_from_array(PROGRAM_ID);
const EVENT_AUTHORITY: Pubkey = pubkey!("D1ZN9Wj1fRSUQfCjhvnu1hqDMT7hzjzBBpi12nVniYD6");
const ILM_BASE: Pubkey = pubkey!("MFGQxwAmB91SwuYX36okv2Qmdc9aMuHTwWGUrp4AtB1");
const ATA: Pubkey = pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const TOKEN: Pubkey = Pubkey::new_from_array(token::PROGRAM_ID);
const TOKEN_2022: Pubkey = Pubkey::new_from_array(token_2022::PROGRAM_ID);
const SYSTEM: Pubkey = Pubkey::new_from_array([0; 32]);

#[derive(Debug, PartialEq, Eq)]
pub struct PoolInitialization {
    pub lb_pair: Pubkey,
    pub bin_step: u16,
    pub token_mint_x: Pubkey,
    pub token_mint_y: Pubkey,
    pub reserve_x: Pubkey,
    pub reserve_y: Pubkey,
    pub token_program_x: Pubkey,
    pub token_program_y: Pubkey,
    pub oracle: Pubkey,
    pub funder: Pubkey,
    /// Additional signer for the permissioned layouts.
    pub base: Option<Pubkey>,
}

fn pda(seeds: &[&[u8]]) -> Option<Pubkey> {
    Pubkey::try_find_program_address(seeds, &DLMM).map(|p| p.0)
}

// The canonical CustomizableParams prefix is complete. Only three distinct
// flag/suffix combinations are evidenced (slots 367137547, 481693285,
// 419469243). The extra zeros have no documented semantics.
fn custom_step(mut payload: &[u8]) -> Option<u16> {
    let params = CustomizableParams::deserialize(&mut payload).ok()?;
    if params.base_factor == 0 || params.activation_type != 1 || params.base_fee_power_factor != 0 || params.padding != [0; 62] {
        return None;
    }
    match (params.has_alpha_vault, params.activation_point, params.creator_pool_on_off_control, payload) {
        (false, None | Some(1..), false, [0]) | (true, Some(1..), true, [0, 0]) => Some(params.bin_step),
        _ => None,
    }
}

// @meteora-ag/dlmm 1.2.2, InitPermissionPairIx. This predates the
// base_fee_power_factor and protocol_share fields.
#[derive(BorshDeserialize)]
struct PermissionArgs {
    active_id: i32,
    bin_step: u16,
    base_factor: u16,
    min_bin_id: i32,
    max_bin_id: i32,
    _lock_duration: u64,
    activation_type: u8,
}

fn permission_step(payload: &[u8]) -> Option<u16> {
    let args = PermissionArgs::try_from_slice(payload).ok()?;
    (args.base_factor > 0 && args.activation_type <= 1 && args.min_bin_id <= args.active_id && args.active_id <= args.max_bin_id).then_some(args.bin_step)
}

fn custom_accounts(a: &[Pubkey]) -> Option<()> {
    if a[13] != SYSTEM || !matches!(a[11], TOKEN | TOKEN_2022) || a[12] != TOKEN {
        return None;
    }
    for (mint, badge, token, account) in [(a[2], a[9], a[11], a[7]), (a[3], a[10], a[12], a[14])] {
        if badge != DLMM && badge != pda(&[b"token_badge", mint.as_ref()])? {
            return None;
        }
        let (ata, _) = Pubkey::try_find_program_address(&[a[8].as_ref(), token.as_ref(), mint.as_ref()], &ATA)?;
        if account != ata {
            return None;
        }
    }
    Some(())
}

/// Match an outer initializer and its direct LbPairCreate event from the
/// same owned transaction with validated account indexes. Require successful
/// execution, signers, allocations and reserve setup in the consumer.
pub fn decode(ix: &InstructionView<'_>, event: &InstructionView<'_>) -> Option<PoolInitialization> {
    if !ix.is_root()
        || event.is_root()
        || event.stack_height() != 2
        // Both views borrow the original compiled instruction. Byte equality
        // alone would also admit a sibling with identical arguments.
        || !std::ptr::eq(ix.data(), event.compiled_instruction().data())
        || ix.program_id().0.as_slice() != PROGRAM_ID
        || event.program_id().0.as_slice() != PROGRAM_ID
        || !matches!(event.accounts().as_slice(), [authority] if authority.0.as_slice() == EVENT_AUTHORITY.as_ref())
    {
        return None;
    }
    let creation = unpack_lb_pair_create(event.data()).ok()?;
    let (selector, payload) = ix.data().split_first_chunk::<8>()?;
    let a = ix
        .accounts()
        .iter()
        .map(|k| Pubkey::try_from(k.0.as_slice()).ok())
        .collect::<Option<Vec<_>>>()?;
    let n = a.len();
    if !a.ends_with(&[EVENT_AUTHORITY, DLMM]) {
        return None;
    }
    let (step, base, custom) = match (*selector, n) {
        // Pre-preset layout observed in slots 232597581 and 234675350.
        (INITIALIZE_LB_PAIR, 13) => (InitializeLbPairInstruction::try_from_slice(payload).ok()?.bin_step, None, false),
        // @meteora-ag/dlmm 1.0.6, initializePermissionLbPair with preset.
        (INITIALIZE_PERMISSION_LB_PAIR, 15) => {
            let args = InitializeLbPairInstruction::try_from_slice(payload).ok()?;
            if a[8] != pda(&[b"preset_parameter", &args.bin_step.to_le_bytes()])? {
                return None;
            }
            (args.bin_step, Some(a[0]), false)
        }
        (INITIALIZE_PERMISSION_LB_PAIR, 14) => (permission_step(payload)?, Some(a[0]), false),
        (INITIALIZE_CUSTOMIZABLE_PERMISSIONLESS_LB_PAIR2, 17) => (custom_step(payload)?, None, true),
        _ => return None,
    };
    let (funder, token_program_x, token_program_y) = if custom {
        custom_accounts(&a)?;
        (a[8], a[11], a[12])
    } else {
        if a[n - 5..n - 2] != [TOKEN, SYSTEM, rent::ID] {
            return None;
        }
        (a[n - 6], TOKEN, TOKEN)
    };

    let pair = &a[usize::from(base.is_some())..];
    let (lb_pair, x, y) = (pair[0], pair[2], pair[3]);
    if pair[1] != DLMM || x == y || step == 0 || (lb_pair, step, x, y) != (creation.lb_pair, creation.bin_step, creation.token_x, creation.token_y) {
        return None;
    }
    // Sort only for PDA derivation. The emitted token order is X, Y.
    let (lo, hi) = (x.min(y), x.max(y));
    let expected = match base {
        Some(key) => pda(&[key.as_ref(), lo.as_ref(), hi.as_ref(), &step.to_le_bytes()])?,
        None if custom => pda(&[ILM_BASE.as_ref(), lo.as_ref(), hi.as_ref()])?,
        None => pda(&[lo.as_ref(), hi.as_ref(), &step.to_le_bytes()])?,
    };
    if lb_pair != expected
        || pair[4] != pda(&[lb_pair.as_ref(), x.as_ref()])?
        || pair[5] != pda(&[lb_pair.as_ref(), y.as_ref()])?
        || pair[6] != pda(&[b"oracle", lb_pair.as_ref()])?
    {
        return None;
    }
    Some(PoolInitialization {
        lb_pair,
        bin_step: step,
        token_mint_x: x,
        token_mint_y: y,
        reserve_x: pair[4],
        reserve_y: pair[5],
        token_program_x,
        token_program_y,
        oracle: pair[6],
        funder,
        base,
    })
}
