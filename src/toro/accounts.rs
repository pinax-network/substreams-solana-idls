//! Toro protocol accounts and instruction account maps.

use crate::common::ParseError;
use crate::toro::types::*;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;
use substreams_solana::block_view::InstructionView;

// Account discriminators (sha256("account:<Name>")[..8])
pub const ACTORREFCOUNTER: [u8; 8] = [20, 90, 96, 239, 186, 44, 72, 18];
pub const LAUNCHEDLST: [u8; 8] = [21, 133, 222, 65, 210, 113, 127, 4];
pub const MANAGEDPAIR: [u8; 8] = [189, 204, 231, 244, 153, 226, 142, 74];
pub const PAIRACTORREF: [u8; 8] = [141, 183, 0, 35, 140, 4, 81, 96];
pub const PROTOCOLCONFIG: [u8; 8] = [207, 91, 250, 28, 152, 179, 215, 209];
pub const ROUTERCONFIG: [u8; 8] = [147, 20, 81, 135, 46, 251, 46, 139];
pub const WRAPVAULT: [u8; 8] = [153, 25, 148, 64, 88, 1, 43, 102];

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ActorRefCounter {
    pub scope: Pubkey,
    pub actor: Pubkey,
    pub state: ActorRefState,
    pub bump: u8,
    pub _pad: [u8; 7],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct LaunchedLst {
    pub mint: Pubkey,
    pub stake_pool: Pubkey,
    pub stake_pool_program: Pubkey,
    pub withdraw_authority: Pubkey,
    pub reserve_stake: Pubkey,
    pub validator_list: Pubkey,
    pub manager_fee_account: Pubkey,
    pub paired_quote_mint: Pubkey,
    pub managed_pair_pda: Pubkey,
    pub creator: Pubkey,
    pub total_harvested: u64,
    pub total_burned: u64,
    pub total_liq_routed: u64,
    pub total_torosol_burned: u64,
    pub total_creator_fees: u64,
    pub total_crank_tips: u64,
    pub launch_slot: u64,
    pub min_harvest_threshold: u64,
    pub last_harvest_ts: i64,
    pub last_epoch_cranked: u64,
    pub min_crank_cooldown_secs: u32,
    pub transfer_fee_bps: u16,
    pub creator_harvest_bps: u16,
    pub burn_share_bps: u16,
    pub add_liq_share_bps: u16,
    pub max_spot_twap_dev_bps: u16,
    pub aggro_preset: u8,
    pub decimals: u8,
    pub bump: u8,
    pub has_managed_pair: u8,
    pub transfer_hook_enabled: u8,
    pub pool_fee_flags: u8,
    pub sol_deposit_fee_bps: u16,
    pub sol_withdrawal_fee_bps: u16,
    pub transfer_fee_lever: FeeLever,
    pub slot_ref_config: SlotReferenceFeeConfig,
    pub twap_ring: TwapRingBuffer,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ManagedPair {
    pub twap_ring: PairTwapRing,
    pub whirlpool_fee_lever: PairFeeLever,
    pub burn_split_lever: PairFeeLever,
    pub slot_ref_config: PairSlotRefConfig,
    pub last_backing_ratio_x64: [u64; 2],
    pub min_rebalance_slots: u64,
    pub last_rebalance_slot: u64,
    pub rebalance_count: u64,
    pub crank_count: u64,
    pub total_asset_burned: u64,
    pub total_torosol_burned: u64,
    pub total_liq_added_asset: u64,
    pub total_liq_added_torosol: u64,
    pub pending_add_liq_asset: u64,
    pub pending_add_liq_torosol: u64,
    pub pending_protocol_sink_asset: u64,
    pub pending_slot_ref_asset: u64,
    pub pending_slot_ref_torosol: u64,
    pub total_creator_harvested_asset: u64,
    pub total_creator_harvested_torosol: u64,
    pub vault_slot_ref_slot: u64,
    pub vault_slot_ref_count: u64,
    pub vault_window: u64,
    pub vault_window_count: u64,
    pub min_harvest_threshold: u64,
    pub min_crank_cooldown_secs: i64,
    pub last_rebalance_ts: i64,
    pub keeper_bounty_pool_asset: u64,
    pub keeper_bounty_pool_torosol: u64,
    pub depth_allocated_total: u64,
    pub width_allocated_total: u64,
    pub min_expand_surplus: u64,
    pub tick_lower: i32,
    pub tick_upper: i32,
    pub lower_width_ticks: i32,
    pub upper_width_ticks: i32,
    pub hysteresis_ticks: i32,
    pub last_floor_tick: i32,
    pub tick_spacing_i32: i32,
    pub flags: u32,
    pub tick_spacing: u16,
    pub creator_harvest_bps: u16,
    pub crank_tip_bps: u16,
    pub protocol_fee_bps_floor: u16,
    pub max_spot_twap_dev_bps: u16,
    pub inventory_imbalance_bps: u16,
    pub keeper_bounty_bps: u16,
    pub bridge_edges_count: u16,
    pub asset_mint: Pubkey,
    pub torosol_mint: Pubkey,
    pub backing_account: Pubkey,
    pub backing_program: Pubkey,
    pub whirlpool: Pubkey,
    pub whirlpools_config: Pubkey,
    pub token_vault_a: Pubkey,
    pub token_vault_b: Pubkey,
    pub position: Pubkey,
    pub position_mint: Pubkey,
    pub position_token_account: Pubkey,
    pub pair_asset_ata: Pubkey,
    pub pair_torosol_ata: Pubkey,
    pub creator: Pubkey,
    pub creator_fee_asset_ata: Pubkey,
    pub creator_fee_torosol_ata: Pubkey,
    pub pair_kind: u8,
    pub torosol_is_a: u8,
    pub asset_decimals: u8,
    pub bump: u8,
    pub sol_bridge_bump: u8,
    pub graph_expand_enabled: u8,
    pub _pad: [u8; 2],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct PairActorRef {
    pub window: u64,
    pub window_count: u64,
    pub slot: u64,
    pub slot_count: u64,
    pub total_fees_paid_asset: u64,
    pub total_fees_paid_torosol: u64,
    pub managed_pair: Pubkey,
    pub actor: Pubkey,
    pub bump: u8,
    pub _pad: [u8; 7],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct ProtocolConfig {
    pub torosol_mint: Pubkey,
    pub torosol_stake_pool: Pubkey,
    pub torosol_stake_pool_program: Pubkey,
    pub authority: Pubkey,
    pub launch_fee_lamports: u64,
    pub total_torosol_burned: u64,
    pub total_sol_burned_to_sink: u64,
    pub total_launches: u64,
    pub total_wraps: u64,
    pub total_managed_pairs: u64,
    pub protocol_fee_bps: u16,
    pub crank_tip_bps: u16,
    pub burn_share_bps: u16,
    pub add_liq_share_bps: u16,
    pub router_fee_bps: u16,
    pub aggro_preset: u8,
    pub bump: u8,
    pub sink_bump: u8,
    pub _pad: [u8; 3],
    pub protocol_fee_lever: FeeLever,
    pub router_fee_lever: FeeLever,
    pub slot_ref_config: SlotReferenceFeeConfig,
    pub twap_ring: TwapRingBuffer,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct RouterConfig {
    pub torosol_mint: Pubkey,
    pub torosol_stake_pool: Pubkey,
    pub reference_whirlpool: Pubkey,
    pub total_routes: u64,
    pub total_sol_routed: u64,
    pub last_cranked_sol_routed: u64,
    pub total_fees_skimmed_lamports: u64,
    pub total_torosol_burned: u64,
    pub crank_tip_bps: u16,
    pub aggro_preset: u8,
    pub bump: u8,
    pub fee_vault_bump: u8,
    pub _pad: [u8; 3],
    pub fee_lever: FeeLever,
    pub slot_ref_config: SlotReferenceFeeConfig,
    pub twap_ring: TwapRingBuffer,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct WrapVault {
    pub unwrapped_mint: Pubkey,
    pub unwrapped_token_program: Pubkey,
    pub wrapped_mint: Pubkey,
    pub escrow: Pubkey,
    pub fee_vault: Pubkey,
    pub protocol_fee_treasury: Pubkey,
    pub creator: Pubkey,
    pub creator_fee_account: Pubkey,
    pub managed_pair: Pubkey,
    pub vault_id: u64,
    pub max_fee: u64,
    pub min_initial_wrap: u64,
    pub min_harvest_threshold: u64,
    pub total_wrapped_burned: u64,
    pub total_torosol_burned: u64,
    pub total_protocol_fees_unwrapped: u64,
    pub total_referral_wrapped: u64,
    pub total_creator_harvested: u64,
    pub total_slot_ref_fees: u64,
    pub total_unwrap_fees_retained: u64,
    pub total_keeper_tips_paid: u64,
    pub auction_start_ts: i64,
    pub auction_duration_secs: u64,
    pub auction_start_price_torosol: u64,
    pub auction_min_torosol_bid: u64,
    pub transfer_fee_lever: FeeLever,
    pub unwrap_fee_lever: FeeLever,
    pub referral_fee_lever: FeeLever,
    pub slot_ref_config: SlotReferenceFeeConfig,
    pub twap_ring: TwapRingBuffer,
    pub protocol_fee_bps: u16,
    pub crank_tip_bps: u16,
    pub creator_harvest_bps: u16,
    pub burn_share_bps: u16,
    pub aggro_preset: u8,
    pub enable_transfer_hook: u8,
    pub unwrapped_decimals: u8,
    pub bump: u8,
    pub wrapped_mint_bump: u8,
    pub escrow_bump: u8,
    pub fee_vault_bump: u8,
    pub treasury_bump: u8,
    pub wrap_depth: u8,
    pub wrap_fee_flags: u8,
    pub wrap_fee_bps: u16,
    pub wrap_fee_min_bps: u16,
    pub wrap_fee_max_bps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToroAccount {
    ActorRefCounter(ActorRefCounter),
    LaunchedLst(LaunchedLst),
    ManagedPair(ManagedPair),
    PairActorRef(PairActorRef),
    ProtocolConfig(ProtocolConfig),
    RouterConfig(RouterConfig),
    WrapVault(WrapVault),
}

impl<'a> TryFrom<&'a [u8]> for ToroAccount {
    type Error = ParseError;

    fn try_from(data: &'a [u8]) -> Result<Self, Self::Error> {
        if data.len() < 8 {
            return Err(ParseError::TooShort(data.len()));
        }
        let (disc, payload) = data.split_at(8);
        let discriminator: [u8; 8] = disc.try_into().expect("slice len 8");
        Ok(match discriminator {
            ACTORREFCOUNTER => Self::ActorRefCounter(ActorRefCounter::try_from_slice(payload)?),
            LAUNCHEDLST => Self::LaunchedLst(LaunchedLst::try_from_slice(payload)?),
            MANAGEDPAIR => Self::ManagedPair(ManagedPair::try_from_slice(payload)?),
            PAIRACTORREF => Self::PairActorRef(PairActorRef::try_from_slice(payload)?),
            PROTOCOLCONFIG => Self::ProtocolConfig(ProtocolConfig::try_from_slice(payload)?),
            ROUTERCONFIG => Self::RouterConfig(RouterConfig::try_from_slice(payload)?),
            WRAPVAULT => Self::WrapVault(WrapVault::try_from_slice(payload)?),
            other => return Err(ParseError::Unknown(other)),
        })
    }
}

/// Convenience wrapper that forwards to `TryFrom`.
pub fn unpack(data: &[u8]) -> Result<ToroAccount, ParseError> {
    ToroAccount::try_from(data)
}

accounts!(
    AcceptStakePoolManagerAccounts,
    get_accept_stake_pool_manager_accounts,
    {
        current_manager,
        launched_lst,
        lst_stake_pool_program,
        lst_stake_pool,
        new_manager_fee_ata,
        event_authority,
        program,
    }
);

accounts!(
    BootstrapMandatoryTorosolPoolAccounts,
    get_bootstrap_mandatory_torosol_pool_accounts,
    {
        payer,
        creator,
        config,
        asset_mint,
        backing_account,
        torosol_stake_pool,
        whirlpool,
        position,
        position_token_account,
        pair_asset_ata,
        pair_torosol_ata,
        creator_fee_asset_ata,
        creator_fee_torosol_ata,
        managed_pair,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    BurnToTorosolSinkAccounts,
    get_burn_to_torosol_sink_accounts,
    {
        funder,
        config,
        sink_pda,
        sink_torosol_ata,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_ata,
        torosol_referrer_ata,
        torosol_mint,
        system_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    BurnTorosolSinkAccounts,
    get_burn_torosol_sink_accounts,
    {
        authority,
        config,
        source_torosol_ata,
        torosol_mint,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    BuyProtocolFeesWithTorosolAccounts,
    get_buy_protocol_fees_with_torosol_accounts,
    {
        buyer,
        protocol_config,
        wrap_vault,
        unwrapped_mint,
        protocol_fee_treasury,
        buyer_unwrapped_ata,
        torosol_mint,
        buyer_torosol_ata,
        unwrapped_token_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    CollectGraphEdgeFeesAccounts,
    get_collect_graph_edge_fees_accounts,
    {
        caller,
        managed_pair,
        bridge_whirlpool,
        bridge_position,
        bridge_position_token_account,
        mint_a,
        mint_b,
        pda_ata_a,
        pda_ata_b,
        vault_a,
        vault_b,
        tick_array_lower,
        tick_array_upper,
        caller_bounty_torosol_ata,
        pair_torosol_ata,
        torosol_mint,
        token_program_a,
        token_program_b,
        memo_program,
        orca_program,
        event_authority,
        program,
    }
);

accounts!(
    Crank6040Accounts,
    get_crank_60_40_accounts,
    {
        caller,
        config,
        managed_pair,
        asset_mint,
        torosol_mint,
        whirlpool,
        position,
        position_token_account,
        pair_asset_ata,
        pair_torosol_ata,
        token_vault_a,
        token_vault_b,
        tick_array_lower,
        tick_array_upper,
        caller_tip_asset_ata,
        caller_tip_torosol_ata,
        creator_fee_asset_ata,
        creator_fee_torosol_ata,
        token_program_a,
        token_program_b,
        memo_program,
        orca_program,
        event_authority,
        program,
    }
);

accounts!(
    CrankAdaptiveFeeAccounts,
    get_crank_adaptive_fee_accounts,
    {
        caller,
        managed_pair,
        backing_account,
        torosol_stake_pool,
        wrapped_escrow,
        wrapped_underlying_mint,
        asset_mint,
        whirlpools_config,
        whirlpool,
        orca_program,
        event_authority,
        program,
    }
);

accounts!(
    CrankEpochStakePoolAccounts,
    get_crank_epoch_stake_pool_accounts,
    {
        cranker,
        config,
        launched_lst,
        lst_stake_pool_program,
        lst_stake_pool,
        lst_withdraw_authority,
        lst_validator_list,
        lst_reserve_stake,
        lst_manager_fee_ata,
        lst_mint,
        lst_fee_ata,
        cranker_lst_ata,
        token_2022_program,
    }
);

accounts!(
    CrankHarvestAndBurnAccounts,
    get_crank_harvest_and_burn_accounts,
    {
        cranker,
        config,
        launched_lst,
        lst_mint,
        lst_fee_ata,
        managed_pair_lst_ata,
        cranker_lst_ata,
        creator_lst_ata,
        lst_stake_pool_program,
        lst_stake_pool,
        lst_withdraw_authority,
        lst_reserve_stake,
        lst_validator_list,
        lst_manager_fee_ata,
        sink_pda,
        sink_torosol_ata,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_ata,
        torosol_mint,
        clock,
        stake_history,
        stake_program,
        system_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    CrankLstFeeLeverAccounts,
    get_crank_lst_fee_lever_accounts,
    {
        cranker,
        launched_lst,
        lst_mint,
        lst_stake_pool,
        torosol_stake_pool,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    CrankProtocolFeeLeverAccounts,
    get_crank_protocol_fee_lever_accounts,
    {
        cranker,
        config,
        torosol_stake_pool,
        event_authority,
        program,
    }
);

accounts!(
    CrankRouterFeeLeverAccounts,
    get_crank_router_fee_lever_accounts,
    {
        caller,
        router_config,
        router_fee_vault,
        torosol_stake_pool,
        reference_whirlpool,
        system_program,
    }
);

accounts!(
    CrankWrapFeeLeversAccounts,
    get_crank_wrap_fee_levers_accounts,
    {
        cranker,
        wrap_vault,
        wrapped_mint,
        escrow,
        fee_vault,
        cranker_wrapped_ata,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    CreateWrappedMintAccounts,
    get_create_wrapped_mint_accounts,
    {
        payer,
        protocol_config,
        wrap_vault,
        unwrapped_mint,
        wrapped_mint,
        escrow,
        fee_vault,
        protocol_fee_treasury,
        unwrapped_token_program,
        token_2022_program,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    CreatorSetLstFeeAccounts,
    get_creator_set_lst_fee_accounts,
    {
        creator,
        launched_lst,
        lst_mint,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    CreatorSetProtocolFeeAccounts,
    get_creator_set_protocol_fee_accounts,
    {
        authority,
        config,
        event_authority,
        program,
    }
);

accounts!(
    CreatorSetWrapFeeLeversAccounts,
    get_creator_set_wrap_fee_levers_accounts,
    {
        creator,
        wrap_vault,
        wrapped_mint,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    CreatorTunePairLeversAccounts,
    get_creator_tune_pair_levers_accounts,
    {
        creator,
        managed_pair,
    }
);

accounts!(
    DepositSolWithReferralAccounts,
    get_deposit_sol_with_referral_accounts,
    {
        depositor,
        config,
        launched_lst,
        actor_ref,
        lst_stake_pool_program,
        lst_stake_pool,
        lst_withdraw_authority,
        lst_reserve_stake,
        lst_manager_fee_ata,
        referrer_lst_ata,
        depositor_lst_ata,
        lst_mint,
        sink_pda,
        sink_torosol_ata,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_ata,
        torosol_mint,
        system_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    ExecuteTransferHookAdapterAccounts,
    get_execute_transfer_hook_adapter_accounts,
    {
        launched_lst,
        source_ref,
        dest_ref,
        source_token_account,
        source_actor,
        dest_actor,
        event_authority,
        program,
    }
);

accounts!(
    FlushProtocolSinkAccounts,
    get_flush_protocol_sink_accounts,
    {
        caller,
        config,
        managed_pair,
        asset_mint,
        torosol_mint,
        whirlpool,
        pair_asset_ata,
        pair_torosol_ata,
        token_vault_a,
        token_vault_b,
        tick_array_0,
        tick_array_1,
        tick_array_2,
        oracle,
        token_program_a,
        token_program_b,
        memo_program,
        orca_program,
        event_authority,
        program,
    }
);

accounts!(
    FlushRouterFeeVaultToSinkAccounts,
    get_flush_router_fee_vault_to_sink_accounts,
    {
        caller,
        router_config,
        protocol_config,
        router_fee_vault,
        torosol_sink_pda,
        torosol_sink_ata,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_account,
        torosol_mint,
        token_2022_program,
        system_program,
    }
);

accounts!(
    FlushWsolProtocolFeesAccounts,
    get_flush_wsol_protocol_fees_accounts,
    {
        cranker,
        protocol_config,
        wrap_vault,
        wsol_mint,
        protocol_fee_treasury,
        wsol_unwrap_buffer,
        sol_bridge,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_account,
        torosol_mint,
        vault_torosol_sink_ata,
        token_program,
        token_2022_program,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    HandleGraphAccounts,
    get_handle_graph_accounts,
    {
        caller,
        managed_pair,
        target_whirlpool,
        target_whirlpools_config,
        counterparty_member,
        pyth_price_update,
        target_position,
        target_position_token_account,
        target_mint_a,
        target_mint_b,
        pda_ata_a,
        pda_ata_b,
        target_vault_a,
        target_vault_b,
        tick_array_lower,
        tick_array_upper,
        caller_bounty_torosol_ata,
        pair_torosol_ata,
        torosol_mint,
        token_program_a,
        token_program_b,
        memo_program,
        orca_program,
        event_authority,
        program,
    }
);

accounts!(
    InitActorRefCounterAccounts,
    get_init_actor_ref_counter_accounts,
    {
        payer,
        actor,
        actor_ref,
        system_program,
    }
);

accounts!(
    InitProtocolConfigAccounts,
    get_init_protocol_config_accounts,
    {
        payer,
        config,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    InitRouterConfigAccounts,
    get_init_router_config_accounts,
    {
        payer,
        router_config,
        router_fee_vault,
        system_program,
    }
);

accounts!(
    InitWrapActorRefAccounts,
    get_init_wrap_actor_ref_accounts,
    {
        payer,
        wrap_vault,
        actor,
        actor_ref,
        system_program,
    }
);

accounts!(
    LstMintFromWsolAccounts,
    get_lst_mint_from_wsol_accounts,
    {
        payer,
        swap_authority,
        wsol_source,
        lst_destination,
        wsol_mint,
        lst_mint,
        referral_token_account,
        native_token_program,
        lst_token_program,
        system_program,
        stake_pool_program,
        stake_pool,
        withdraw_authority,
        reserve_stake,
        manager_fee_account,
        sol_bridge,
        wsol_bridge,
    }
);

accounts!(
    LstRedeemToWsolAccounts,
    get_lst_redeem_to_wsol_accounts,
    {
        swap_authority,
        lst_source,
        wsol_destination,
        wsol_mint,
        lst_mint,
        lst_token_program,
        native_token_program,
        stake_pool_program,
        stake_pool,
        withdraw_authority,
        reserve_stake,
        manager_fee_account,
        clock,
        stake_history,
        stake_program,
    }
);

accounts!(
    QuoteViewAccounts,
    get_quote_view_accounts,
    {
        primary_account,
    }
);

accounts!(
    RebalanceInventoryAccounts,
    get_rebalance_inventory_accounts,
    {
        caller,
        managed_pair,
        sol_bridge,
        asset_stake_pool,
        asset_withdraw_authority,
        asset_reserve_stake,
        asset_manager_fee_account,
        asset_mint,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_account,
        torosol_mint,
        pair_asset_ata,
        pair_torosol_ata,
        caller_bounty_torosol_ata,
        whirlpool,
        position,
        clock_sysvar,
        stake_history_sysvar,
        stake_program,
        system_program,
        token_2022_program,
        asset_stake_pool_program,
        torosol_stake_pool_program,
        event_authority,
        program,
    }
);

accounts!(
    RebalanceRangeAccounts,
    get_rebalance_range_accounts,
    {
        funder,
        managed_pair,
        backing_account,
        torosol_stake_pool,
        wrapped_escrow,
        wrapped_underlying_mint,
        asset_mint,
        torosol_mint,
        whirlpool,
        position,
        position_token_account,
        pair_asset_ata,
        pair_torosol_ata,
        token_vault_a,
        token_vault_b,
        existing_tick_array_lower,
        existing_tick_array_upper,
        new_tick_array_lower,
        new_tick_array_upper,
        token_program_a,
        token_program_b,
        memo_program,
        orca_program,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    RecenterToFloorAccounts,
    get_recenter_to_floor_accounts,
    {
        funder,
        new_position_mint,
        managed_pair,
        backing_account,
        torosol_stake_pool,
        wrapped_escrow,
        wrapped_underlying_mint,
        asset_mint,
        torosol_mint,
        whirlpool,
        old_position,
        old_position_mint,
        old_position_token_account,
        new_position,
        new_position_token_account,
        pair_asset_ata,
        pair_torosol_ata,
        token_vault_a,
        token_vault_b,
        old_tick_array_lower,
        old_tick_array_upper,
        new_tick_array_lower,
        new_tick_array_upper,
        token_program_a,
        token_program_b,
        token_2022_program,
        associated_token_program,
        metadata_update_auth,
        memo_program,
        orca_program,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    RegisterOrLaunchLstAccounts,
    get_register_or_launch_lst_accounts,
    {
        payer,
        config,
        launched_lst,
        stake_pool_program,
        stake_pool,
        withdraw_authority,
        lst_mint,
        paired_quote_mint,
        sink_pda,
        sink_or_payer_torosol_ata,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_ata,
        torosol_referrer_ata,
        torosol_mint,
        system_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    RenounceLstCreatorAccounts,
    get_renounce_lst_creator_accounts,
    {
        creator,
        launched_lst,
        event_authority,
        program,
    }
);

accounts!(
    RenouncePairCreatorAccounts,
    get_renounce_pair_creator_accounts,
    {
        creator,
        managed_pair,
        event_authority,
        program,
    }
);

accounts!(
    RenounceProtocolAuthorityAccounts,
    get_renounce_protocol_authority_accounts,
    {
        authority,
        config,
        event_authority,
        program,
    }
);

accounts!(
    RenounceRouterCreatorAccounts,
    get_renounce_router_creator_accounts,
    {
        creator,
        router_config,
    }
);

accounts!(
    RenounceWrapCreatorAccounts,
    get_renounce_wrap_creator_accounts,
    {
        creator,
        wrap_vault,
        event_authority,
        program,
    }
);

accounts!(
    RouteViaTorosolPoolAccounts,
    get_route_via_torosol_pool_accounts,
    {
        payer,
        swap_authority,
        user_wsol_account,
        user_asset_account,
        wsol_mint,
        asset_mint,
        torosol_mint,
        native_token_program,
        asset_token_program,
        torosol_token_program,
        system_program,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_account,
        torosol_referral_account,
        clock,
        stake_history,
        stake_program,
        sol_bridge,
        wsol_bridge,
        torosol_bridge,
        orca_whirlpool_program,
        memo_program,
        whirlpool,
        token_vault_a,
        token_vault_b,
        tick_array_0,
        tick_array_1,
        tick_array_2,
        oracle,
    }
);

accounts!(
    RouterInitReferralAccounts,
    get_router_init_referral_accounts,
    {
        payer,
        lst_mint,
        referral_token_account,
        lst_token_program,
        system_program,
    }
);

accounts!(
    SwapLstToLstAccounts,
    get_swap_lst_to_lst_accounts,
    {
        swap_authority,
        lst_a_source,
        lst_b_destination,
        sol_bridge,
        system_program,
        clock,
        stake_history,
        stake_program,
        lst_a_mint,
        lst_a_token_program,
        pool_a_program,
        pool_a,
        pool_a_withdraw_authority,
        pool_a_reserve_stake,
        pool_a_manager_fee_account,
        lst_b_mint,
        lst_b_token_program,
        pool_b_program,
        pool_b,
        pool_b_withdraw_authority,
        pool_b_reserve_stake,
        pool_b_manager_fee_account,
        pool_b_referral_token_account,
    }
);

accounts!(
    SwapManagedPairAccounts,
    get_swap_managed_pair_accounts,
    {
        trader,
        managed_pair,
        actor_ref,
        asset_mint,
        torosol_mint,
        whirlpool,
        trader_ata_a,
        trader_ata_b,
        pair_asset_ata,
        pair_torosol_ata,
        token_vault_a,
        token_vault_b,
        tick_array_0,
        tick_array_1,
        tick_array_2,
        oracle,
        token_program_a,
        token_program_b,
        memo_program,
        orca_program,
        system_program,
        event_authority,
        program,
    }
);

accounts!(
    UnwrapAccounts,
    get_unwrap_accounts,
    {
        user_authority,
        wrap_vault,
        unwrapped_mint,
        wrapped_mint,
        escrow,
        user_wrapped_ata,
        user_unwrapped_ata,
        unwrapped_token_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    UnwrapRouteAccounts,
    get_unwrap_route_accounts,
    {
        swap_authority,
        wrap_vault,
        unwrapped_mint,
        unwrapped_token_program,
        wrapped_mint,
        wrapped_token_program,
        escrow,
        user_wrapped_source,
        user_unwrapped_destination,
    }
);

accounts!(
    UpdateRouterFeeLeverAccounts,
    get_update_router_fee_lever_accounts,
    {
        creator,
        router_config,
    }
);

accounts!(
    WithdrawSolWithRatchetAccounts,
    get_withdraw_sol_with_ratchet_accounts,
    {
        withdrawer,
        config,
        launched_lst,
        actor_ref,
        lst_stake_pool_program,
        lst_stake_pool,
        lst_withdraw_authority,
        lst_reserve_stake,
        lst_manager_fee_ata,
        withdrawer_lst_ata,
        lst_mint,
        sink_pda,
        sink_torosol_ata,
        torosol_stake_pool_program,
        torosol_stake_pool,
        torosol_withdraw_authority,
        torosol_reserve_stake,
        torosol_manager_fee_ata,
        torosol_mint,
        clock,
        stake_history,
        stake_program,
        system_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    WrapAccounts,
    get_wrap_accounts,
    {
        user_authority,
        wrap_vault,
        unwrapped_mint,
        wrapped_mint,
        escrow,
        user_unwrapped_ata,
        user_wrapped_ata,
        unwrapped_token_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    WrapCrankHarvestAndBurnAccounts,
    get_wrap_crank_harvest_and_burn_accounts,
    {
        cranker,
        protocol_config,
        wrap_vault,
        unwrapped_mint,
        wrapped_mint,
        escrow,
        fee_vault,
        protocol_fee_treasury,
        cranker_wrapped_ata,
        creator_fee_ata,
        unwrapped_token_program,
        token_2022_program,
        event_authority,
        program,
    }
);

accounts!(
    WrapRouteAccounts,
    get_wrap_route_accounts,
    {
        swap_authority,
        wrap_vault,
        unwrapped_mint,
        unwrapped_token_program,
        wrapped_mint,
        wrapped_token_program,
        escrow,
        user_unwrapped_source,
        user_wrapped_destination,
        referrer_wrapped_account,
    }
);

accounts!(
    WrappedLstToWsolAccounts,
    get_wrapped_lst_to_wsol_accounts,
    {
        payer,
        swap_authority,
        wrapped_lst_source,
        wsol_destination,
        wsol_mint,
        lst_mint,
        native_token_program,
        lst_token_program,
        system_program,
        stake_pool_program,
        stake_pool,
        withdraw_authority,
        reserve_stake,
        manager_fee_account,
        clock,
        stake_history,
        stake_program,
        sol_bridge,
        lst_bridge,
        wrap_vault,
        wrapped_mint,
        wrapped_token_program,
        wrap_escrow,
    }
);

accounts!(
    WsolToWrappedLstAccounts,
    get_wsol_to_wrapped_lst_accounts,
    {
        payer,
        swap_authority,
        wsol_source,
        wrapped_lst_destination,
        wsol_mint,
        lst_mint,
        lst_referral_token_account,
        native_token_program,
        lst_token_program,
        system_program,
        stake_pool_program,
        stake_pool,
        withdraw_authority,
        reserve_stake,
        manager_fee_account,
        sol_bridge,
        wsol_bridge,
        lst_bridge,
        wrap_vault,
        wrapped_mint,
        wrapped_token_program,
        wrap_escrow,
        wrap_referrer_account,
    }
);
