//! Toro protocol events. Discriminators are the first 8 bytes of sha256("event:<Name>").

use crate::common::ParseError;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

// Event discriminators (sha256("event:<Name>")[..8])
pub const ADAPTIVEFEECRANKED: [u8; 8] = [226, 200, 29, 31, 93, 47, 163, 201];
pub const CRANK6040EXECUTED: [u8; 8] = [201, 176, 52, 199, 50, 125, 145, 120];
pub const CREATORRENOUNCED: [u8; 8] = [46, 42, 204, 251, 112, 177, 19, 238];
pub const FEELEVERCRANKED: [u8; 8] = [53, 29, 222, 57, 217, 211, 143, 63];
pub const GRAPHEDGEFEESCOLLECTED: [u8; 8] = [214, 118, 63, 21, 176, 188, 48, 224];
pub const GRAPHHANDLED: [u8; 8] = [235, 29, 241, 187, 161, 232, 157, 135];
pub const INVENTORYREBALANCED: [u8; 8] = [178, 119, 39, 223, 178, 45, 129, 112];
pub const LSTCRANKHARVESTED: [u8; 8] = [103, 231, 173, 128, 230, 8, 35, 88];
pub const LSTLAUNCHED: [u8; 8] = [199, 91, 194, 218, 225, 179, 227, 215];
pub const MANAGEDPAIRBOOTSTRAPPED: [u8; 8] = [252, 120, 121, 116, 171, 6, 80, 196];
pub const MANAGEDSWAPEXECUTED: [u8; 8] = [187, 10, 118, 48, 131, 140, 75, 100];
pub const PAIRCREATORRENOUNCED: [u8; 8] = [61, 35, 152, 69, 12, 244, 232, 88];
pub const PROTOCOLFEESAUCTIONEDTOTOROSOLBURN: [u8; 8] = [112, 82, 15, 77, 189, 184, 229, 250];
pub const PROTOCOLINITIALIZED: [u8; 8] = [173, 122, 168, 254, 9, 118, 76, 132];
pub const RANGEMANAGED: [u8; 8] = [84, 107, 224, 251, 240, 171, 193, 158];
pub const ROUTERCONFIGINITIALIZED: [u8; 8] = [131, 83, 193, 62, 37, 247, 35, 21];
pub const ROUTERFEELEVERUPDATED: [u8; 8] = [247, 165, 180, 108, 244, 45, 76, 185];
pub const ROUTERQUOTERESULT: [u8; 8] = [246, 20, 63, 43, 150, 113, 105, 204];
pub const ROUTERSINKBURNEVENT: [u8; 8] = [126, 94, 250, 83, 17, 213, 20, 222];
pub const ROUTERSWAPEVENT: [u8; 8] = [91, 31, 73, 33, 178, 2, 31, 79];
pub const SLOTREFFEEASSESSED: [u8; 8] = [200, 233, 215, 103, 254, 214, 93, 235];
pub const TOKENSUNWRAPPED: [u8; 8] = [11, 102, 83, 71, 141, 179, 195, 105];
pub const TOKENSWRAPPED: [u8; 8] = [25, 49, 38, 144, 135, 125, 102, 139];
pub const TOROSOLBURNEDTOSINK: [u8; 8] = [49, 164, 173, 52, 190, 236, 40, 224];
pub const WRAPCREATORRENOUNCED: [u8; 8] = [96, 101, 42, 159, 159, 191, 204, 63];
pub const WRAPFEELEVERSUPDATED: [u8; 8] = [4, 225, 168, 120, 53, 217, 114, 235];
pub const WRAPPEDFEESHARVESTEDANDBURNED: [u8; 8] = [36, 115, 229, 116, 27, 41, 23, 221];
pub const WRAPPEDMINTCREATED: [u8; 8] = [119, 166, 63, 145, 189, 125, 129, 79];
pub const WSOLPROTOCOLFEESFLUSHED: [u8; 8] = [148, 156, 25, 181, 97, 37, 216, 162];

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct AdaptiveFeeCranked {
    pub managed_pair: Pubkey,
    pub whirlpool_fee_bps: u16,
    pub burn_bps: u16,
    pub twap_vol_bps: u64,
    pub spot_vs_floor_div_bps: u64,
    pub obs_recorded: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Crank6040Executed {
    pub managed_pair: Pubkey,
    pub asset_burned: u64,
    pub torosol_burned: u64,
    pub asset_added_liq: u64,
    pub torosol_added_liq: u64,
    pub liquidity_delta_lo: u64,
    pub protocol_sink_asset: u64,
    pub burn_bps_used: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorRenounced {
    pub scope: Pubkey,
    pub previous_creator: Pubkey,
    pub zeroed_harvest_share: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct FeeLeverCranked {
    pub scope: Pubkey,
    pub lever_kind: u8,
    pub old_bps: u16,
    pub new_bps: u16,
    pub twap_vol_bps: u16,
    pub observed: u8,
    pub slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct GraphEdgeFeesCollected {
    pub managed_pair: Pubkey,
    pub bridge_whirlpool: Pubkey,
    pub bridge_position: Pubkey,
    pub collected_a: u64,
    pub collected_b: u64,
    pub queued_asset_for_60_40: u64,
    pub queued_torosol_for_60_40: u64,
    pub keeper_bounty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct GraphHandled {
    pub managed_pair: Pubkey,
    pub target_whirlpool: Pubkey,
    pub mode: u8,
    pub edge_tier: u8,
    pub amount_routed: u64,
    pub depth_total: u64,
    pub width_total: u64,
    pub bridge_edges_count: u16,
    pub keeper_bounty: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct InventoryRebalanced {
    pub managed_pair: Pubkey,
    pub asset_converted: u64,
    pub torosol_received: u64,
    pub keeper_bounty_paid: u64,
    pub direction: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct LstCrankHarvested {
    pub mint: Pubkey,
    pub cranker: Pubkey,
    pub harvested: u64,
    pub burned_lst: u64,
    pub add_liq_lst: u64,
    pub protocol_fee_lst: u64,
    pub torosol_burned: u64,
    pub creator_share: u64,
    pub crank_tip: u64,
    pub nav_after_x64_lo: u64,
    pub nav_after_x64_hi: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct LstLaunched {
    pub mint: Pubkey,
    pub stake_pool: Pubkey,
    pub stake_pool_program: Pubkey,
    pub paired_quote_mint: Pubkey,
    pub managed_pair_pda: Pubkey,
    pub creator: Pubkey,
    pub transfer_fee_bps: u16,
    pub creator_harvest_bps: u16,
    pub aggro_preset: u8,
    pub fee_mode: u8,
    pub launch_fee_torosol_burned: u64,
    pub launch_slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ManagedPairBootstrapped {
    pub managed_pair: Pubkey,
    pub asset_mint: Pubkey,
    pub whirlpool: Pubkey,
    pub pair_kind: u8,
    pub torosol_is_a: u8,
    pub tick_lower: i32,
    pub tick_upper: i32,
    pub burn_bps: u16,
    pub creator_harvest_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ManagedSwapExecuted {
    pub managed_pair: Pubkey,
    pub actor: Pubkey,
    pub amount_in: u64,
    pub amount_out: u64,
    pub slot_ref_fee_bps: u16,
    pub slot_ref_fee_paid: u64,
    pub a_to_b: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PairCreatorRenounced {
    pub managed_pair: Pubkey,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ProtocolFeesAuctionedToToroSolBurn {
    pub wrap_vault: Pubkey,
    pub unwrapped_mint: Pubkey,
    pub buyer: Pubkey,
    pub torosol_burned: u64,
    pub tokens_claimed: u64,
    pub next_start_price_torosol: u64,
    pub total_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ProtocolInitialized {
    pub torosol_mint: Pubkey,
    pub protocol_fee_bps: u16,
    pub crank_tip_bps: u16,
    pub launch_fee_lamports: u64,
    pub router_fee_bps: u16,
    pub aggro_preset: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RangeManaged {
    pub managed_pair: Pubkey,
    pub old_tick_lower: i32,
    pub old_tick_upper: i32,
    pub new_tick_lower: i32,
    pub new_tick_upper: i32,
    pub floor_tick: i32,
    pub new_liquidity_lo: u64,
    pub mode: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouterConfigInitialized {
    pub creator: Pubkey,
    pub aggro_preset: u8,
    pub mode: u8,
    pub initial_fee_bps: u16,
    pub max_fee_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouterFeeLeverUpdated {
    pub actor: Pubkey,
    pub new_bps: u16,
    pub twap_vol_bps: u16,
    pub observed: u8,
    pub mode: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouterQuoteResult {
    pub route_kind: u8,
    pub amount_in: u64,
    pub quoted_out: u64,
    pub router_fee_lamports: u64,
    pub referral_fee_tokens: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouterSinkBurnEvent {
    pub sol_deposited: u64,
    pub torosol_burned: u64,
    pub total_router_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouterSwapEvent {
    pub route_kind: u8,
    pub actor: Pubkey,
    pub input_mint: Pubkey,
    pub output_mint: Pubkey,
    pub amount_in: u64,
    pub amount_out: u64,
    pub router_fee_lamports: u64,
    pub slot_ref_bps: u16,
    pub torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct SlotRefFeeAssessed {
    pub scope: Pubkey,
    pub actor: Pubkey,
    pub pre_fee_amount: u64,
    pub effective_bps: u16,
    pub fee_amount: u64,
    pub own_slot_ordinal: u64,
    pub window_m: u64,
    pub slot: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct TokensUnwrapped {
    pub wrap_vault: Pubkey,
    pub wrapped_mint: Pubkey,
    pub user: Pubkey,
    pub wrapped_burned: u64,
    pub gross_unwrapped: u64,
    pub actual_unwrapped_out: u64,
    pub retained_fee_unwrapped: u64,
    pub slot_ref_fee_bps: u16,
    pub escrow_after: u64,
    pub supply_after: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct TokensWrapped {
    pub wrap_vault: Pubkey,
    pub wrapped_mint: Pubkey,
    pub user: Pubkey,
    pub referrer: Pubkey,
    pub actual_in: u64,
    pub user_wrapped_out: u64,
    pub referrer_wrapped_out: u64,
    pub slot_ref_fee_taken: u64,
    pub escrow_after: u64,
    pub supply_after: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ToroSolBurnedToSink {
    pub funder: Pubkey,
    pub sol_lamports: u64,
    pub torosol_burned: u64,
    pub total_torosol_burned: u64,
    pub source_tag: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrapCreatorRenounced {
    pub wrap_vault: Pubkey,
    pub previous_creator: Pubkey,
    pub zeroed_creator_harvest: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrapFeeLeversUpdated {
    pub wrap_vault: Pubkey,
    pub wrapped_mint: Pubkey,
    pub actor: Pubkey,
    pub transfer_fee_bps: u16,
    pub unwrap_fee_bps: u16,
    pub referral_fee_bps: u16,
    pub creator_harvest_bps: u16,
    pub twap_vol_bps: u16,
    pub keeper_bounty_paid: u64,
    pub is_creator_override: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrappedFeesHarvestedAndBurned {
    pub wrap_vault: Pubkey,
    pub wrapped_mint: Pubkey,
    pub cranker: Pubkey,
    pub harvested_wrapped: u64,
    pub burned_wrapped: u64,
    pub protocol_unwrapped: u64,
    pub torosol_burned: u64,
    pub crank_tip_wrapped: u64,
    pub creator_wrapped: u64,
    pub escrow_after: u64,
    pub supply_after: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrappedMintCreated {
    pub wrap_vault: Pubkey,
    pub unwrapped_mint: Pubkey,
    pub wrapped_mint: Pubkey,
    pub escrow: Pubkey,
    pub creator: Pubkey,
    pub vault_id: u64,
    pub transfer_fee_bps: u16,
    pub unwrap_fee_bps: u16,
    pub wrap_referral_bps: u16,
    pub protocol_fee_bps: u16,
    pub creator_harvest_bps: u16,
    pub aggro_preset: u8,
    pub fee_lever_mode: u8,
    pub enable_transfer_hook: u8,
    pub launch_torosol_burned: u64,
    pub wrap_depth: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WsolProtocolFeesFlushed {
    pub wrap_vault: Pubkey,
    pub cranker: Pubkey,
    pub wsol_flushed: u64,
    pub torosol_burned: u64,
    pub total_torosol_burned: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToroEvent {
    AdaptiveFeeCranked(AdaptiveFeeCranked),
    Crank6040Executed(Crank6040Executed),
    CreatorRenounced(CreatorRenounced),
    FeeLeverCranked(FeeLeverCranked),
    GraphEdgeFeesCollected(GraphEdgeFeesCollected),
    GraphHandled(GraphHandled),
    InventoryRebalanced(InventoryRebalanced),
    LstCrankHarvested(LstCrankHarvested),
    LstLaunched(LstLaunched),
    ManagedPairBootstrapped(ManagedPairBootstrapped),
    ManagedSwapExecuted(ManagedSwapExecuted),
    PairCreatorRenounced(PairCreatorRenounced),
    ProtocolFeesAuctionedToToroSolBurn(ProtocolFeesAuctionedToToroSolBurn),
    ProtocolInitialized(ProtocolInitialized),
    RangeManaged(RangeManaged),
    RouterConfigInitialized(RouterConfigInitialized),
    RouterFeeLeverUpdated(RouterFeeLeverUpdated),
    RouterQuoteResult(RouterQuoteResult),
    RouterSinkBurnEvent(RouterSinkBurnEvent),
    RouterSwapEvent(RouterSwapEvent),
    SlotRefFeeAssessed(SlotRefFeeAssessed),
    TokensUnwrapped(TokensUnwrapped),
    TokensWrapped(TokensWrapped),
    ToroSolBurnedToSink(ToroSolBurnedToSink),
    WrapCreatorRenounced(WrapCreatorRenounced),
    WrapFeeLeversUpdated(WrapFeeLeversUpdated),
    WrappedFeesHarvestedAndBurned(WrappedFeesHarvestedAndBurned),
    WrappedMintCreated(WrappedMintCreated),
    WsolProtocolFeesFlushed(WsolProtocolFeesFlushed),
}

impl<'a> TryFrom<&'a [u8]> for ToroEvent {
    type Error = ParseError;

    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        if data.len() < 8 {
            return Err(ParseError::TooShort(data.len()));
        }
        let (disc, payload) = data.split_at(8);
        let discriminator: [u8; 8] = disc.try_into().expect("slice len 8");
        Ok(match discriminator {
            ADAPTIVEFEECRANKED => Self::AdaptiveFeeCranked(AdaptiveFeeCranked::try_from_slice(payload)?),
            CRANK6040EXECUTED => Self::Crank6040Executed(Crank6040Executed::try_from_slice(payload)?),
            CREATORRENOUNCED => Self::CreatorRenounced(CreatorRenounced::try_from_slice(payload)?),
            FEELEVERCRANKED => Self::FeeLeverCranked(FeeLeverCranked::try_from_slice(payload)?),
            GRAPHEDGEFEESCOLLECTED => Self::GraphEdgeFeesCollected(GraphEdgeFeesCollected::try_from_slice(payload)?),
            GRAPHHANDLED => Self::GraphHandled(GraphHandled::try_from_slice(payload)?),
            INVENTORYREBALANCED => Self::InventoryRebalanced(InventoryRebalanced::try_from_slice(payload)?),
            LSTCRANKHARVESTED => Self::LstCrankHarvested(LstCrankHarvested::try_from_slice(payload)?),
            LSTLAUNCHED => Self::LstLaunched(LstLaunched::try_from_slice(payload)?),
            MANAGEDPAIRBOOTSTRAPPED => Self::ManagedPairBootstrapped(ManagedPairBootstrapped::try_from_slice(payload)?),
            MANAGEDSWAPEXECUTED => Self::ManagedSwapExecuted(ManagedSwapExecuted::try_from_slice(payload)?),
            PAIRCREATORRENOUNCED => Self::PairCreatorRenounced(PairCreatorRenounced::try_from_slice(payload)?),
            PROTOCOLFEESAUCTIONEDTOTOROSOLBURN => Self::ProtocolFeesAuctionedToToroSolBurn(ProtocolFeesAuctionedToToroSolBurn::try_from_slice(payload)?),
            PROTOCOLINITIALIZED => Self::ProtocolInitialized(ProtocolInitialized::try_from_slice(payload)?),
            RANGEMANAGED => Self::RangeManaged(RangeManaged::try_from_slice(payload)?),
            ROUTERCONFIGINITIALIZED => Self::RouterConfigInitialized(RouterConfigInitialized::try_from_slice(payload)?),
            ROUTERFEELEVERUPDATED => Self::RouterFeeLeverUpdated(RouterFeeLeverUpdated::try_from_slice(payload)?),
            ROUTERQUOTERESULT => Self::RouterQuoteResult(RouterQuoteResult::try_from_slice(payload)?),
            ROUTERSINKBURNEVENT => Self::RouterSinkBurnEvent(RouterSinkBurnEvent::try_from_slice(payload)?),
            ROUTERSWAPEVENT => Self::RouterSwapEvent(RouterSwapEvent::try_from_slice(payload)?),
            SLOTREFFEEASSESSED => Self::SlotRefFeeAssessed(SlotRefFeeAssessed::try_from_slice(payload)?),
            TOKENSUNWRAPPED => Self::TokensUnwrapped(TokensUnwrapped::try_from_slice(payload)?),
            TOKENSWRAPPED => Self::TokensWrapped(TokensWrapped::try_from_slice(payload)?),
            TOROSOLBURNEDTOSINK => Self::ToroSolBurnedToSink(ToroSolBurnedToSink::try_from_slice(payload)?),
            WRAPCREATORRENOUNCED => Self::WrapCreatorRenounced(WrapCreatorRenounced::try_from_slice(payload)?),
            WRAPFEELEVERSUPDATED => Self::WrapFeeLeversUpdated(WrapFeeLeversUpdated::try_from_slice(payload)?),
            WRAPPEDFEESHARVESTEDANDBURNED => Self::WrappedFeesHarvestedAndBurned(WrappedFeesHarvestedAndBurned::try_from_slice(payload)?),
            WRAPPEDMINTCREATED => Self::WrappedMintCreated(WrappedMintCreated::try_from_slice(payload)?),
            WSOLPROTOCOLFEESFLUSHED => Self::WsolProtocolFeesFlushed(WsolProtocolFeesFlushed::try_from_slice(payload)?),
            other => return Err(ParseError::Unknown(other)),
        })
    }
}

/// Convenience wrapper that forwards to `TryFrom`.
///
/// Inner self-CPI event instructions start with the Anchor event CPI tag.
/// Pass the bytes after that 8-byte tag.
pub fn unpack(data: &[u8]) -> Result<ToroEvent, ParseError> {
    ToroEvent::try_from(data)
}
