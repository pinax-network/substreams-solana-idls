//! Toro protocol instructions. Discriminators are one byte.

use crate::common::ParseError;
use crate::toro::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

// -----------------------------------------------------------------------------
// Discriminators (one-byte instruction tags)
// -----------------------------------------------------------------------------
pub const ACCEPT_STAKE_POOL_MANAGER: u8 = 56;
pub const BOOTSTRAP_MANDATORY_TOROSOL_POOL: u8 = 20;
pub const BURN_TO_TOROSOL_SINK: u8 = 3;
pub const BURN_TOROSOL_SINK: u8 = 4;
pub const BUY_PROTOCOL_FEES_WITH_TOROSOL: u8 = 15;
pub const COLLECT_GRAPH_EDGE_FEES: u8 = 31;
pub const CRANK_60_40: u8 = 21;
pub const CRANK_ADAPTIVE_FEE: u8 = 24;
pub const CRANK_EPOCH_STAKE_POOL: u8 = 50;
pub const CRANK_HARVEST_AND_BURN: u8 = 2;
pub const CRANK_LST_FEE_LEVER: u8 = 5;
pub const CRANK_PROTOCOL_FEE_LEVER: u8 = 51;
pub const CRANK_ROUTER_FEE_LEVER: u8 = 43;
pub const CRANK_WRAP_FEE_LEVERS: u8 = 16;
pub const CREATE_WRAPPED_MINT: u8 = 10;
pub const CREATOR_SET_LST_FEE: u8 = 6;
pub const CREATOR_SET_PROTOCOL_FEE: u8 = 52;
pub const CREATOR_SET_WRAP_FEE_LEVERS: u8 = 17;
pub const CREATOR_TUNE_PAIR_LEVERS: u8 = 25;
pub const DEPOSIT_SOL_WITH_REFERRAL: u8 = 9;
pub const EXECUTE_TRANSFER_HOOK_ADAPTER: u8 = 54;
pub const FLUSH_PROTOCOL_SINK: u8 = 28;
pub const FLUSH_ROUTER_FEE_VAULT_TO_SINK: u8 = 47;
pub const FLUSH_WSOL_PROTOCOL_FEES: u8 = 14;
pub const HANDLE_GRAPH: u8 = 30;
pub const INIT_ACTOR_REF_COUNTER: u8 = 8;
pub const INIT_PROTOCOL_CONFIG: u8 = 0;
pub const INIT_ROUTER_CONFIG: u8 = 42;
pub const INIT_WRAP_ACTOR_REF: u8 = 19;
pub const LST_MINT_FROM_WSOL: u8 = 34;
pub const LST_REDEEM_TO_WSOL: u8 = 35;
pub const QUOTE_VIEW: u8 = 46;
pub const REBALANCE_INVENTORY: u8 = 29;
pub const REBALANCE_RANGE: u8 = 22;
pub const RECENTER_TO_FLOOR: u8 = 23;
pub const REGISTER_OR_LAUNCH_LST: u8 = 1;
pub const RENOUNCE_LST_CREATOR: u8 = 7;
pub const RENOUNCE_PAIR_CREATOR: u8 = 26;
pub const RENOUNCE_PROTOCOL_AUTHORITY: u8 = 53;
pub const RENOUNCE_ROUTER_CREATOR: u8 = 45;
pub const RENOUNCE_WRAP_CREATOR: u8 = 18;
pub const ROUTE_VIA_TOROSOL_POOL: u8 = 41;
pub const ROUTER_INIT_REFERRAL: u8 = 33;
pub const SWAP_LST_TO_LST: u8 = 36;
pub const SWAP_MANAGED_PAIR: u8 = 27;
pub const UNWRAP: u8 = 12;
pub const UNWRAP_ROUTE: u8 = 38;
pub const UPDATE_ROUTER_FEE_LEVER: u8 = 44;
pub const WITHDRAW_SOL_WITH_RATCHET: u8 = 55;
pub const WRAP: u8 = 11;
pub const WRAP_CRANK_HARVEST_AND_BURN: u8 = 13;
pub const WRAP_ROUTE: u8 = 37;
pub const WRAPPED_LST_TO_WSOL: u8 = 40;
pub const WSOL_TO_WRAPPED_LST: u8 = 39;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToroInstruction {
    AcceptStakePoolManager,
    BootstrapMandatoryTorosolPool(BootstrapMandatoryTorosolPoolInstruction),
    BurnToTorosolSink(BurnToTorosolSinkInstruction),
    BurnTorosolSink(BurnTorosolSinkInstruction),
    BuyProtocolFeesWithTorosol(BuyProtocolFeesWithTorosolInstruction),
    CollectGraphEdgeFees(CollectGraphEdgeFeesInstruction),
    Crank6040(Crank6040Instruction),
    CrankAdaptiveFee,
    CrankEpochStakePool,
    CrankHarvestAndBurn(CrankHarvestAndBurnInstruction),
    CrankLstFeeLever,
    CrankProtocolFeeLever,
    CrankRouterFeeLever,
    CrankWrapFeeLevers,
    CreateWrappedMint(CreateWrappedMintInstruction),
    CreatorSetLstFee(CreatorSetLstFeeInstruction),
    CreatorSetProtocolFee(CreatorSetProtocolFeeInstruction),
    CreatorSetWrapFeeLevers(CreatorSetWrapFeeLeversInstruction),
    CreatorTunePairLevers(CreatorTunePairLeversInstruction),
    DepositSolWithReferral(DepositSolWithReferralInstruction),
    ExecuteTransferHookAdapter(ExecuteTransferHookAdapterInstruction),
    FlushProtocolSink(FlushProtocolSinkInstruction),
    FlushRouterFeeVaultToSink(FlushRouterFeeVaultToSinkInstruction),
    FlushWsolProtocolFees(FlushWsolProtocolFeesInstruction),
    HandleGraph(HandleGraphInstruction),
    InitActorRefCounter(InitActorRefCounterInstruction),
    InitProtocolConfig(InitProtocolConfigInstruction),
    InitRouterConfig(InitRouterConfigInstruction),
    InitWrapActorRef,
    LstMintFromWsol(LstMintFromWsolInstruction),
    LstRedeemToWsol(LstRedeemToWsolInstruction),
    QuoteView(QuoteViewInstruction),
    RebalanceInventory(RebalanceInventoryInstruction),
    RebalanceRange(RebalanceRangeInstruction),
    RecenterToFloor(RecenterToFloorInstruction),
    RegisterOrLaunchLst(RegisterOrLaunchLstInstruction),
    RenounceLstCreator(RenounceLstCreatorInstruction),
    RenouncePairCreator,
    RenounceProtocolAuthority,
    RenounceRouterCreator,
    RenounceWrapCreator(RenounceWrapCreatorInstruction),
    RouteViaTorosolPool(RouteViaTorosolPoolInstruction),
    RouterInitReferral,
    SwapLstToLst(SwapLstToLstInstruction),
    SwapManagedPair(SwapManagedPairInstruction),
    Unwrap(UnwrapInstruction),
    UnwrapRoute(UnwrapRouteInstruction),
    UpdateRouterFeeLever(UpdateRouterFeeLeverInstruction),
    WithdrawSolWithRatchet(WithdrawSolWithRatchetInstruction),
    Wrap(WrapInstruction),
    WrapCrankHarvestAndBurn,
    WrapRoute(WrapRouteInstruction),
    WrappedLstToWsol(WrappedLstToWsolInstruction),
    WsolToWrappedLst(WsolToWrappedLstInstruction),
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BootstrapMandatoryTorosolPoolInstruction {
    pub args: BootstrapPairArgs,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BurnToTorosolSinkInstruction {
    pub lamports: u64,
    pub min_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BurnTorosolSinkInstruction {
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BuyProtocolFeesWithTorosolInstruction {
    pub max_torosol_in: u64,
    pub min_tokens_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CollectGraphEdgeFeesInstruction {
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Crank6040Instruction {
    pub harvest_withheld_mint: bool,
    pub collect_lp_fees: bool,
    pub withheld_source_count: u8,
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CrankHarvestAndBurnInstruction {
    pub min_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreateWrappedMintInstruction {
    pub vault_id: u64,
    pub params: CreateWrappedMintParams,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorSetLstFeeInstruction {
    pub new_fee_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorSetProtocolFeeInstruction {
    pub new_protocol_fee_bps: u16,
    pub new_router_fee_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorSetWrapFeeLeversInstruction {
    pub params: CreatorSetWrapLeversParams,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorTunePairLeversInstruction {
    pub args: CreatorTuneLeversArgs,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct DepositSolWithReferralInstruction {
    pub lamports: u64,
    pub min_lst_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ExecuteTransferHookAdapterInstruction {
    pub amount: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct FlushProtocolSinkInstruction {
    pub min_torosol_burned: u64,
    pub sqrt_price_limit: u128,
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct FlushRouterFeeVaultToSinkInstruction {
    pub min_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct FlushWsolProtocolFeesInstruction {
    pub min_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct HandleGraphInstruction {
    pub expand_width: bool,
    pub is_new_edge: bool,
    pub max_oracle_age_secs: i64,
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct InitActorRefCounterInstruction {
    pub scope: Pubkey,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct InitProtocolConfigInstruction {
    pub protocol_fee_bps: u16,
    pub crank_tip_bps: u16,
    pub launch_fee_lamports: u64,
    pub router_fee_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct InitRouterConfigInstruction {
    pub aggro_preset: u8,
    pub mode: u8,
    pub initial_fee_bps: u16,
    pub min_fee_bps: u16,
    pub max_fee_bps: u16,
    pub crank_tip_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct LstMintFromWsolInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct LstRedeemToWsolInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct QuoteViewInstruction {
    pub route_kind: u8,
    pub amount_in: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RebalanceInventoryInstruction {
    pub min_torosol_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RebalanceRangeInstruction {
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RecenterToFloorInstruction {
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RegisterOrLaunchLstInstruction {
    pub aggro_preset: u8,
    pub fee_mode: u8,
    pub creator_harvest_bps: u16,
    pub burn_share_bps: u16,
    pub min_harvest_threshold: u64,
    pub min_crank_cooldown_secs: u32,
    pub pay_in_torosol: u8,
    pub torosol_launch_fee_amount: u64,
    pub min_torosol_burned: u64,
    pub allow_transfer_hook: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RenounceLstCreatorInstruction {
    pub zero_creator_harvest: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RenounceWrapCreatorInstruction {
    pub zero_creator_harvest: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouteViaTorosolPoolInstruction {
    pub amount_in: u64,
    pub min_out: u64,
    pub direction: u8,
    pub sqrt_price_limit: u128,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct SwapLstToLstInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct SwapManagedPairInstruction {
    pub amount_in: u64,
    pub min_amount_out: u64,
    pub sqrt_price_limit: u128,
    pub a_to_b: bool,
    pub hook_a_len: u8,
    pub hook_b_len: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct UnwrapInstruction {
    pub amount: u64,
    pub min_unwrapped_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct UnwrapRouteInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct UpdateRouterFeeLeverInstruction {
    pub new_bps: u16,
    pub new_min_bps: u16,
    pub new_max_bps: u16,
    pub new_base_bps: u16,
    pub new_max_step_bps: u16,
    pub new_target_vol_bps: u16,
    pub new_flash_detonate_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WithdrawSolWithRatchetInstruction {
    pub lst_amount: u64,
    pub min_sol_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrapInstruction {
    pub amount: u64,
    pub min_wrapped_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrapRouteInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrappedLstToWsolInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WsolToWrappedLstInstruction {
    pub amount_in: u64,
    pub min_out: u64,
}

impl<'a> TryFrom<&'a [u8]> for ToroInstruction {
    type Error = ParseError;

    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        if data.is_empty() {
            return Err(ParseError::TooShort(data.len()));
        }
        let discriminator = data[0];
        let payload = &data[1..];
        Ok(match discriminator {
            ACCEPT_STAKE_POOL_MANAGER => Self::AcceptStakePoolManager,
            BOOTSTRAP_MANDATORY_TOROSOL_POOL => Self::BootstrapMandatoryTorosolPool(BootstrapMandatoryTorosolPoolInstruction::try_from_slice(payload)?),
            BURN_TO_TOROSOL_SINK => Self::BurnToTorosolSink(BurnToTorosolSinkInstruction::try_from_slice(payload)?),
            BURN_TOROSOL_SINK => Self::BurnTorosolSink(BurnTorosolSinkInstruction::try_from_slice(payload)?),
            BUY_PROTOCOL_FEES_WITH_TOROSOL => Self::BuyProtocolFeesWithTorosol(BuyProtocolFeesWithTorosolInstruction::try_from_slice(payload)?),
            COLLECT_GRAPH_EDGE_FEES => Self::CollectGraphEdgeFees(CollectGraphEdgeFeesInstruction::try_from_slice(payload)?),
            CRANK_60_40 => Self::Crank6040(Crank6040Instruction::try_from_slice(payload)?),
            CRANK_ADAPTIVE_FEE => Self::CrankAdaptiveFee,
            CRANK_EPOCH_STAKE_POOL => Self::CrankEpochStakePool,
            CRANK_HARVEST_AND_BURN => Self::CrankHarvestAndBurn(CrankHarvestAndBurnInstruction::try_from_slice(payload)?),
            CRANK_LST_FEE_LEVER => Self::CrankLstFeeLever,
            CRANK_PROTOCOL_FEE_LEVER => Self::CrankProtocolFeeLever,
            CRANK_ROUTER_FEE_LEVER => Self::CrankRouterFeeLever,
            CRANK_WRAP_FEE_LEVERS => Self::CrankWrapFeeLevers,
            CREATE_WRAPPED_MINT => Self::CreateWrappedMint(CreateWrappedMintInstruction::try_from_slice(payload)?),
            CREATOR_SET_LST_FEE => Self::CreatorSetLstFee(CreatorSetLstFeeInstruction::try_from_slice(payload)?),
            CREATOR_SET_PROTOCOL_FEE => Self::CreatorSetProtocolFee(CreatorSetProtocolFeeInstruction::try_from_slice(payload)?),
            CREATOR_SET_WRAP_FEE_LEVERS => Self::CreatorSetWrapFeeLevers(CreatorSetWrapFeeLeversInstruction::try_from_slice(payload)?),
            CREATOR_TUNE_PAIR_LEVERS => Self::CreatorTunePairLevers(CreatorTunePairLeversInstruction::try_from_slice(payload)?),
            DEPOSIT_SOL_WITH_REFERRAL => Self::DepositSolWithReferral(DepositSolWithReferralInstruction::try_from_slice(payload)?),
            EXECUTE_TRANSFER_HOOK_ADAPTER => Self::ExecuteTransferHookAdapter(ExecuteTransferHookAdapterInstruction::try_from_slice(payload)?),
            FLUSH_PROTOCOL_SINK => Self::FlushProtocolSink(FlushProtocolSinkInstruction::try_from_slice(payload)?),
            FLUSH_ROUTER_FEE_VAULT_TO_SINK => Self::FlushRouterFeeVaultToSink(FlushRouterFeeVaultToSinkInstruction::try_from_slice(payload)?),
            FLUSH_WSOL_PROTOCOL_FEES => Self::FlushWsolProtocolFees(FlushWsolProtocolFeesInstruction::try_from_slice(payload)?),
            HANDLE_GRAPH => Self::HandleGraph(HandleGraphInstruction::try_from_slice(payload)?),
            INIT_ACTOR_REF_COUNTER => Self::InitActorRefCounter(InitActorRefCounterInstruction::try_from_slice(payload)?),
            INIT_PROTOCOL_CONFIG => Self::InitProtocolConfig(InitProtocolConfigInstruction::try_from_slice(payload)?),
            INIT_ROUTER_CONFIG => Self::InitRouterConfig(InitRouterConfigInstruction::try_from_slice(payload)?),
            INIT_WRAP_ACTOR_REF => Self::InitWrapActorRef,
            LST_MINT_FROM_WSOL => Self::LstMintFromWsol(LstMintFromWsolInstruction::try_from_slice(payload)?),
            LST_REDEEM_TO_WSOL => Self::LstRedeemToWsol(LstRedeemToWsolInstruction::try_from_slice(payload)?),
            QUOTE_VIEW => Self::QuoteView(QuoteViewInstruction::try_from_slice(payload)?),
            REBALANCE_INVENTORY => Self::RebalanceInventory(RebalanceInventoryInstruction::try_from_slice(payload)?),
            REBALANCE_RANGE => Self::RebalanceRange(RebalanceRangeInstruction::try_from_slice(payload)?),
            RECENTER_TO_FLOOR => Self::RecenterToFloor(RecenterToFloorInstruction::try_from_slice(payload)?),
            REGISTER_OR_LAUNCH_LST => Self::RegisterOrLaunchLst(RegisterOrLaunchLstInstruction::try_from_slice(payload)?),
            RENOUNCE_LST_CREATOR => Self::RenounceLstCreator(RenounceLstCreatorInstruction::try_from_slice(payload)?),
            RENOUNCE_PAIR_CREATOR => Self::RenouncePairCreator,
            RENOUNCE_PROTOCOL_AUTHORITY => Self::RenounceProtocolAuthority,
            RENOUNCE_ROUTER_CREATOR => Self::RenounceRouterCreator,
            RENOUNCE_WRAP_CREATOR => Self::RenounceWrapCreator(RenounceWrapCreatorInstruction::try_from_slice(payload)?),
            ROUTE_VIA_TOROSOL_POOL => Self::RouteViaTorosolPool(RouteViaTorosolPoolInstruction::try_from_slice(payload)?),
            ROUTER_INIT_REFERRAL => Self::RouterInitReferral,
            SWAP_LST_TO_LST => Self::SwapLstToLst(SwapLstToLstInstruction::try_from_slice(payload)?),
            SWAP_MANAGED_PAIR => Self::SwapManagedPair(SwapManagedPairInstruction::try_from_slice(payload)?),
            UNWRAP => Self::Unwrap(UnwrapInstruction::try_from_slice(payload)?),
            UNWRAP_ROUTE => Self::UnwrapRoute(UnwrapRouteInstruction::try_from_slice(payload)?),
            UPDATE_ROUTER_FEE_LEVER => Self::UpdateRouterFeeLever(UpdateRouterFeeLeverInstruction::try_from_slice(payload)?),
            WITHDRAW_SOL_WITH_RATCHET => Self::WithdrawSolWithRatchet(WithdrawSolWithRatchetInstruction::try_from_slice(payload)?),
            WRAP => Self::Wrap(WrapInstruction::try_from_slice(payload)?),
            WRAP_CRANK_HARVEST_AND_BURN => Self::WrapCrankHarvestAndBurn,
            WRAP_ROUTE => Self::WrapRoute(WrapRouteInstruction::try_from_slice(payload)?),
            WRAPPED_LST_TO_WSOL => Self::WrappedLstToWsol(WrappedLstToWsolInstruction::try_from_slice(payload)?),
            WSOL_TO_WRAPPED_LST => Self::WsolToWrappedLst(WsolToWrappedLstInstruction::try_from_slice(payload)?),
            other => return Err(ParseError::ByteUnknown(other)),
        })
    }
}

/// Convenience wrapper that forwards to `TryFrom`.
pub fn unpack(data: &[u8]) -> Result<ToroInstruction, ParseError> {
    ToroInstruction::try_from(data)
}
