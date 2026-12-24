//! Shared toro protocol types from the verified on-chain IDL.

use borsh::{BorshDeserialize, BorshSerialize};

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ActorRefState {
    pub withheld_amount: u64,
    pub window: u64,
    pub window_count: u64,
    pub slot: u64,
    pub slot_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BootstrapPairArgs {
    pub pair_kind: u8,
    pub aggro_preset: u8,
    pub whirlpool_fee_mode: u8,
    pub burn_split_mode: u8,
    pub burn_bps: u16,
    pub creator_harvest_bps: u16,
    pub crank_tip_bps: u16,
    pub lower_width_ticks: i32,
    pub upper_width_ticks: i32,
    pub hysteresis_ticks: i32,
    pub min_rebalance_slots: u64,
    pub slot_ref_min_amount: u64,
    pub min_harvest_threshold: u64,
    pub max_spot_twap_dev_bps: u16,
    pub flags: u32,
    pub sol_bridge_bump: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreateWrappedMintParams {
    pub aggro_preset: u8,
    pub fee_lever_mode: u8,
    pub transfer_fee_bps: u16,
    pub min_transfer_fee_bps: u16,
    pub max_transfer_fee_bps: u16,
    pub max_fee: u64,
    pub unwrap_fee_bps: u16,
    pub wrap_referral_bps: u16,
    pub creator_harvest_bps: u16,
    pub protocol_fee_bps: u16,
    pub crank_tip_bps: u16,
    pub burn_share_bps: u16,
    pub min_harvest_threshold: u64,
    pub auction_duration_secs: u64,
    pub auction_start_price_torosol: u64,
    pub auction_min_torosol_bid: u64,
    pub launch_fee_torosol: u64,
    pub enable_transfer_hook: u8,
    pub enable_slot_ref_fee: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorSetWrapLeversParams {
    pub transfer_fee_bps: u16,
    pub unwrap_fee_bps: u16,
    pub referral_fee_bps: u16,
    pub creator_harvest_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct CreatorTuneLeversArgs {
    pub new_whirlpool_fee_bps: Option<u16>,
    pub new_whirlpool_min_bps: Option<u16>,
    pub new_whirlpool_max_bps: Option<u16>,
    pub new_whirlpool_mode: Option<u8>,
    pub new_burn_bps: Option<u16>,
    pub new_burn_mode: Option<u8>,
    pub new_creator_harvest_bps: Option<u16>,
    pub new_crank_tip_bps: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct FeeLever {
    pub creator: [u8; 32],
    pub current_bps: u16,
    pub min_bps: u16,
    pub max_bps: u16,
    pub base_bps: u16,
    pub max_step_bps: u16,
    pub target_vol_bps: u16,
    pub flash_detonate_bps: u16,
    pub mode: u8,
    pub preset: u8,
    pub _pad: [u8; 8],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PairFeeLever {
    pub twap_window_secs: i64,
    pub current_bps: u16,
    pub min_bps: u16,
    pub max_bps: u16,
    pub max_step_bps: u16,
    pub target_vol_bps: u16,
    pub flash_detonate_bps: u16,
    pub flash_trigger_div_bps: u16,
    pub mode: u8,
    pub preset: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PairSlotRefConfig {
    pub slow_window_slots: u64,
    pub min_reference_amount: u64,
    pub slot: u64,
    pub count: u64,
    pub withheld_asset: u64,
    pub withheld_torosol: u64,
    pub floor_bps: u16,
    pub cap_bps: u16,
    pub free_references: u16,
    pub slow_floor_bps: u16,
    pub slow_cap_bps: u16,
    pub slow_free_references: u16,
    pub _pad: [u8; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PairTwapObservation {
    pub timestamp: i64,
    pub slot: u64,
    pub cum_price_x64: [u64; 2],
    pub cum_abs_delta_bps: [u64; 2],
    pub cum_fee_volume: [u64; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PairTwapRing {
    pub obs: [PairTwapObservation; 16],
    pub last_price_x64: [u64; 2],
    pub last_timestamp: i64,
    pub last_slot: u64,
    pub head: u8,
    pub count: u8,
    pub last_eff_vol_bps: u16,
    pub _pad: [u8; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PodU128 {
    pub lo: u64,
    pub hi: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct SlotReferenceFeeConfig {
    pub slow_window_slots: u64,
    pub min_reference_amount: u64,
    pub slot: u64,
    pub count: u64,
    pub total_fee_collected: u64,
    pub floor_basis_points: u16,
    pub cap_basis_points: u16,
    pub free_references: u16,
    pub slow_floor_basis_points: u16,
    pub slow_cap_basis_points: u16,
    pub slow_free_references: u16,
    pub enabled: u8,
    pub _pad: [u8; 3],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct TwapObservation {
    pub timestamp: i64,
    pub slot: u64,
    pub cum_price_x64: PodU128,
    pub cum_abs_delta_bps: PodU128,
    pub cum_fee_volume: PodU128,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct TwapRingBuffer {
    pub last_price_x64: PodU128,
    pub last_crank_ts: i64,
    pub last_crank_slot: u64,
    pub min_obs_spacing_secs: u32,
    pub twap_window_secs: u32,
    pub last_abs_delta_bps: u16,
    pub head_idx: u8,
    pub obs_count: u8,
    pub _pad: [u8; 4],
    pub observations: [TwapObservation; 16],
}
