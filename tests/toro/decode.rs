use substreams_solana_idls::toro::accounts::{self, ToroAccount};
use substreams_solana_idls::toro::events::{self, ToroEvent};
use substreams_solana_idls::toro::instructions::{self, ToroInstruction};
use substreams_solana_idls::toro::{LIVE_PROGRAM_ID, NAMED_PROGRAM_ID};

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/toro/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn program_ids_match_mainnet() {
    assert_eq!(
        NAMED_PROGRAM_ID,
        [13, 69, 154, 193, 92, 105, 86, 48, 148, 56, 69, 111, 236, 50, 31, 243, 10, 253, 213, 26, 213, 90, 20, 44, 184, 226, 183, 194, 249, 76, 138, 135]
    );
    assert_eq!(
        LIVE_PROGRAM_ID,
        [74, 196, 246, 46, 134, 222, 111, 253, 196, 4, 88, 158, 109, 235, 76, 211, 192, 224, 170, 123, 6, 89, 11, 133, 169, 70, 245, 132, 160, 59, 11, 206]
    );
}

#[test]
fn decode_named_wrap_instruction() {
    match instructions::unpack(&fixture("named_wrap_ix.bin")).unwrap() {
        ToroInstruction::Wrap(args) => {
            assert_eq!(args.amount, 2_500_000);
            assert_eq!(args.min_wrapped_out, 1);
        }
        other => panic!("unexpected instruction {other:?}"),
    }
}

#[test]
fn decode_live_create_and_wrap_instructions() {
    match instructions::unpack(&fixture("live_create_wrapped_mint_ix.bin")).unwrap() {
        ToroInstruction::CreateWrappedMint(args) => {
            assert_eq!(args.vault_id, 225_543_686);
        }
        other => panic!("unexpected instruction {other:?}"),
    }
    match instructions::unpack(&fixture("live_init_wrap_actor_ref_ix.bin")).unwrap() {
        ToroInstruction::InitWrapActorRef => {}
        other => panic!("unexpected instruction {other:?}"),
    }
    match instructions::unpack(&fixture("live_wrap_ix.bin")).unwrap() {
        ToroInstruction::Wrap(args) => {
            assert_eq!(args.amount, 4_950_000);
            assert_eq!(args.min_wrapped_out, 1);
        }
        other => panic!("unexpected instruction {other:?}"),
    }
}

#[test]
fn decode_wrap_vaults_and_launched_lst() {
    match accounts::unpack(&fixture("named_wrap_vault.bin")).unwrap() {
        ToroAccount::WrapVault(vault) => {
            assert_eq!(vault.vault_id, 1);
            assert_eq!(vault.unwrapped_mint.to_string(), "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v");
            assert_eq!(vault.wrapped_mint.to_string(), "FYyD1er1MQAquZBfncbVbUcoQyrcucyMLrpMTQnUwwG4");
        }
        other => panic!("unexpected account {other:?}"),
    }
    match accounts::unpack(&fixture("live_wrap_vault.bin")).unwrap() {
        ToroAccount::WrapVault(vault) => {
            assert_eq!(vault.vault_id, 225_543_686);
            assert_eq!(vault.unwrapped_mint.to_string(), "Gmd2K22WVRjhMH7eFfAWNa2y782zKSgHcgd8Gd457Mzt");
            assert_eq!(vault.wrapped_mint.to_string(), "8sWLmrh7YcN2dQMk9T9zH6HrP6eCdTzEVa9qiTkEvCEd");
        }
        other => panic!("unexpected account {other:?}"),
    }
    match accounts::unpack(&fixture("named_launched_lst.bin")).unwrap() {
        ToroAccount::LaunchedLst(lst) => {
            assert_eq!(lst.mint.to_string(), "ARpP8tFULRYiqoMmdAi4yMycVEuqgBnMkUbj8qBmE1av");
            assert_eq!(lst.stake_pool.to_string(), "75h5aG9VPdsVrE9jjUF79zVJJgvQMdLmyHP76RUFGyrh");
        }
        other => panic!("unexpected account {other:?}"),
    }
}

#[test]
fn decode_wrap_events() {
    match events::unpack(&fixture("named_tokens_wrapped_event.bin")).unwrap() {
        ToroEvent::TokensWrapped(event) => {
            assert_eq!(event.actual_in, 2_500_000);
            assert_eq!(event.user_wrapped_out, 2_500_000);
        }
        other => panic!("unexpected event {other:?}"),
    }
    match events::unpack(&fixture("live_event_0.bin")).unwrap() {
        ToroEvent::ToroSolBurnedToSink(event) => {
            assert_eq!(event.torosol_burned, 1_517_138);
            assert_eq!(event.source_tag, 1);
        }
        other => panic!("unexpected event {other:?}"),
    }
    match events::unpack(&fixture("live_event_1.bin")).unwrap() {
        ToroEvent::WrappedMintCreated(event) => {
            assert_eq!(event.vault_id, 225_543_686);
            assert_eq!(event.protocol_fee_bps, 1165);
        }
        other => panic!("unexpected event {other:?}"),
    }
    match events::unpack(&fixture("live_event_2.bin")).unwrap() {
        ToroEvent::TokensWrapped(event) => {
            assert_eq!(event.actual_in, 4_900_500);
            assert_eq!(event.user_wrapped_out, 4_851_495);
        }
        other => panic!("unexpected event {other:?}"),
    }
}

#[test]
fn reject_short_and_unknown_instruction() {
    assert!(instructions::unpack(&[]).is_err());
    assert!(instructions::unpack(&[255, 0, 0]).is_err());
}
