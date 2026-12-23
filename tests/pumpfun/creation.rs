use borsh::BorshSerialize;
use substreams_solana_idls::pumpfun::amm::{
    events::{self, PumpFunAmmEvent},
    instructions::{self, PumpFunAmmInstruction},
};

const CURRENT_INSTRUCTION: &[u8] = include_bytes!("fixtures/create-pool-current.instruction.bin");
const CURRENT_EVENT: &[u8] = include_bytes!("fixtures/create-pool-current.event.bin");
const V2_INSTRUCTION: &[u8] = include_bytes!("fixtures/create-pool-v2.instruction.bin");
const V2_EVENT: &[u8] = include_bytes!("fixtures/create-pool-v2.event.bin");

#[test]
fn captured_current_creation_preserves_every_official_suffix_field() {
    let PumpFunAmmInstruction::CreatePoolV3(init) = instructions::unpack(CURRENT_INSTRUCTION).unwrap() else {
        panic!("wrong current instruction variant")
    };
    let PumpFunAmmEvent::CreatePoolEventV3(event) = events::unpack(CURRENT_EVENT).unwrap() else {
        panic!("wrong current event variant")
    };
    assert_eq!(CURRENT_INSTRUCTION.len(), 70);
    assert_eq!(CURRENT_EVENT.len(), 352);
    assert_eq!(init.base.index, event.base.index);
    assert_eq!(init.base.base_amount_in, event.base.base_amount_in);
    assert_eq!(init.base.quote_amount_in, event.base.quote_amount_in);
    assert_eq!(init.base.coin_creator, event.base.coin_creator);
    assert_eq!(init.creator_fee_bps.0, 100);
    assert_eq!(event.creator_fee_bps, 100);
    assert!(!init.is_mayhem_mode && !event.is_mayhem_mode);
    assert!(!init.is_cashback_coin.0 && !init.can_edit_creator_fee.0 && !event.can_edit_creator_fee);
    assert!(init.is_holder_reward.0 && event.is_holder_reward);
    assert_ne!(event.base.pool.to_bytes(), [0; 32]);
    assert_ne!(event.base.base_mint, event.base.quote_mint);
    // Exact payload roundtrip checks all old and new fields, not just suffixes.
    assert_eq!(borsh::to_vec(&init).unwrap(), CURRENT_INSTRUCTION[8..]);
    assert_eq!(borsh::to_vec(&event).unwrap(), CURRENT_EVENT[16..]);
}

#[test]
fn captured_v2_creation_retains_existing_types_and_payloads() {
    let PumpFunAmmInstruction::CreatePoolV2(init) = instructions::unpack(V2_INSTRUCTION).unwrap() else {
        panic!("wrong historical instruction variant")
    };
    let PumpFunAmmEvent::CreatePoolEventV2(event) = events::unpack(V2_EVENT).unwrap() else {
        panic!("wrong historical event variant")
    };
    assert_eq!(V2_INSTRUCTION.len(), 58);
    assert_eq!(V2_EVENT.len(), 341);
    assert_eq!(init.coin_creator, event.coin_creator);
    assert_eq!(borsh::to_vec(&init).unwrap(), V2_INSTRUCTION[8..]);
    assert_eq!(borsh::to_vec(&event).unwrap(), V2_EVENT[16..]);
    // Public instruction enum's pre-existing Borsh discriminants do not shift.
    assert_eq!(borsh::to_vec(&PumpFunAmmInstruction::Unknown).unwrap(), vec![12]);
    assert_eq!(borsh::to_vec(&PumpFunAmmInstruction::CreatePoolV2(init)).unwrap()[0], 4);
}

#[test]
fn only_complete_supported_creation_lengths_are_admitted() {
    // Historical layouts share the current discriminator and prefix.
    for length in 0..CURRENT_INSTRUCTION.len() {
        let decoded = instructions::unpack(&CURRENT_INSTRUCTION[..length]);
        match length {
            26 => assert!(matches!(decoded, Ok(PumpFunAmmInstruction::CreatePoolV1(_)))),
            58 => assert!(matches!(decoded, Ok(PumpFunAmmInstruction::CreatePoolV2(_)))),
            59 => assert!(matches!(decoded, Ok(PumpFunAmmInstruction::CreatePoolMayhem(_)))),
            60 => assert!(matches!(decoded, Ok(PumpFunAmmInstruction::CreatePoolCashback(_)))),
            _ => assert!(decoded.is_err(), "instruction length {length}"),
        }
    }
    for length in 0..CURRENT_EVENT.len() {
        let decoded = events::unpack(&CURRENT_EVENT[..length]);
        match length {
            309 => assert!(matches!(decoded, Ok(PumpFunAmmEvent::CreatePoolEventV1(_)))),
            341 => assert!(matches!(decoded, Ok(PumpFunAmmEvent::CreatePoolEventV2(_)))),
            342 => assert!(matches!(decoded, Ok(PumpFunAmmEvent::CreatePoolEventMayhem(_)))),
            _ => assert!(decoded.is_err(), "event length {length}"),
        }
    }
    for extra in [1, 2, 8, 12] {
        let mut init = CURRENT_INSTRUCTION.to_vec();
        init.extend(vec![0; extra]);
        assert!(instructions::unpack(&init).is_err());
        let mut event = CURRENT_EVENT.to_vec();
        event.extend(vec![0; extra]);
        assert!(events::unpack(&event).is_err());
    }
}

#[test]
fn malformed_bool_bytes_and_discriminators_are_rejected() {
    for index in [58, 59, 68, 69] {
        let mut init = CURRENT_INSTRUCTION.to_vec();
        init[index] = 2;
        assert!(instructions::unpack(&init).is_err(), "init bool {index}");
    }
    for index in [341, 350, 351] {
        let mut event = CURRENT_EVENT.to_vec();
        event[index] = 2;
        assert!(events::unpack(&event).is_err(), "event bool {index}");
    }
    let mut init = CURRENT_INSTRUCTION.to_vec();
    init[0] ^= 255;
    assert!(instructions::unpack(&init).is_err());
    for index in [0, 8] {
        let mut event = CURRENT_EVENT.to_vec();
        event[index] ^= 255;
        assert!(events::unpack(&event).is_err());
    }
}

#[test]
fn official_option_wrappers_have_no_borsh_option_tag() {
    assert_eq!(borsh::to_vec(&instructions::OptionBool(true)).unwrap(), vec![1]);
    let mut bytes = Vec::new();
    instructions::OptionU64(123).serialize(&mut bytes).unwrap();
    assert_eq!(bytes, 123u64.to_le_bytes());
}

#[test]
fn captured_cashback_creation_is_exact_and_preserves_shared_fields() {
    let raw = include_bytes!("fixtures/create-pool-cashback.instruction.bin");
    let event_raw = include_bytes!("fixtures/create-pool-cashback.event.bin");
    let PumpFunAmmInstruction::CreatePoolCashback(init) = instructions::unpack(raw).unwrap() else {
        panic!("wrong cashback creation variant")
    };
    let PumpFunAmmEvent::CreatePoolEventV3(event) = events::unpack(event_raw).unwrap() else {
        panic!("wrong event variant")
    };
    assert_eq!(raw.len(), 60);
    assert_eq!(event_raw.len(), 352);
    assert_eq!(init.base.index, event.base.index);
    assert_eq!(init.base.base_amount_in, event.base.base_amount_in);
    assert_eq!(init.base.quote_amount_in, event.base.quote_amount_in);
    assert_eq!(init.base.coin_creator, event.base.coin_creator);
    assert_eq!(init.is_mayhem_mode, event.is_mayhem_mode);
    assert!(!init.is_mayhem_mode && !init.is_cashback_coin.0);
    assert_ne!(event.base.pool.to_bytes(), [0; 32]);
    assert_ne!(event.base.base_mint, event.base.quote_mint);
    assert_eq!(borsh::to_vec(&init).unwrap(), raw[8..]);
    assert_eq!(borsh::to_vec(&event).unwrap(), event_raw[16..]);
    let old = instructions::unpack(CURRENT_INSTRUCTION).unwrap();
    assert_eq!(borsh::to_vec(&old).unwrap()[0], 13);
    assert_eq!(borsh::to_vec(&PumpFunAmmInstruction::CreatePoolCashback(init)).unwrap()[0], 14);
}

#[test]
fn cashback_creation_rejects_invalid_bools_and_partial_suffixes() {
    let raw = include_bytes!("fixtures/create-pool-cashback.instruction.bin");
    for pos in [58, 59] {
        let mut damaged = raw.to_vec();
        damaged[pos] = 2;
        assert!(instructions::unpack(&damaged).is_err());
    }
    let mut enabled = raw.to_vec();
    enabled[59] = 1;
    let PumpFunAmmInstruction::CreatePoolCashback(init) = instructions::unpack(&enabled).unwrap() else {
        panic!("wrong cashback creation variant")
    };
    assert!(init.is_cashback_coin.0 && !init.is_mayhem_mode);
    assert_eq!(borsh::to_vec(&init).unwrap(), enabled[8..]);
    assert!(matches!(instructions::unpack(&raw[..59]), Ok(PumpFunAmmInstruction::CreatePoolMayhem(_))));
    let mut oversized = raw.to_vec();
    oversized.push(0);
    assert!(instructions::unpack(&oversized).is_err());
}

#[test]
fn captured_v1_has_a_pool_creator_without_a_coin_creator() {
    let raw = include_bytes!("fixtures/create-pool-v1.instruction.bin");
    let event_raw = include_bytes!("fixtures/create-pool-v1.event.bin");
    let PumpFunAmmInstruction::CreatePoolV1(init) = instructions::unpack(raw).unwrap() else {
        panic!("expected V1 instruction")
    };
    let PumpFunAmmEvent::CreatePoolEventV1(event) = events::unpack(event_raw).unwrap() else {
        panic!("expected V1 event")
    };
    assert_eq!((raw.len(), event_raw.len()), (26, 309));
    assert_eq!(init.index, event.index);
    assert_eq!(init.base_amount_in, event.base_amount_in);
    assert_eq!(init.quote_amount_in, event.quote_amount_in);
    assert_eq!(event.creator.to_string(), "CbAF99HGQnAtnvw67nHesZH7ZwaQZeboYceCH5xNhr4s");
    assert_eq!(event.pool.to_string(), "Gf7sXMoP8iRw4iiXmJ1nq4vxcRycbGXy5RL8a8LnTd3v");
    assert_eq!(borsh::to_vec(&init).unwrap(), raw[8..]);
    assert_eq!(borsh::to_vec(&event).unwrap(), event_raw[16..]);
    assert_eq!(borsh::to_vec(&PumpFunAmmInstruction::CreatePoolV1(init)).unwrap()[0], 3);
}

#[test]
fn captured_mayhem_layouts_roundtrip_each_side_independently() {
    for (raw, event_raw, pool) in [
        (
            &include_bytes!("fixtures/create-pool-mayhem.instruction.bin")[..],
            &include_bytes!("fixtures/create-pool-mayhem.event.bin")[..],
            "EkrznrcYhFH1NYRysbNW5bC1CoxCTt21FJ7SjyesLVue",
        ),
        (
            &include_bytes!("fixtures/create-pool-mayhem-current.instruction.bin")[..],
            &include_bytes!("fixtures/create-pool-mayhem-current.event.bin")[..],
            "6kZR4MQv9uJFt6QwscJ9FrEjKRsADNiVWdszGuu8NuDi",
        ),
        (
            &include_bytes!("fixtures/create-pool-cashback-mayhem.instruction.bin")[..],
            &include_bytes!("fixtures/create-pool-cashback-mayhem.event.bin")[..],
            "DTdtHUx79bmNMnesv3au7pzBKAkB3mUUi8GwUdZ6Suw",
        ),
    ] {
        let (init, mode) = match instructions::unpack(raw).unwrap() {
            PumpFunAmmInstruction::CreatePoolMayhem(init) if raw.len() == 59 => {
                assert_eq!(borsh::to_vec(&init).unwrap(), raw[8..]);
                assert_eq!(borsh::to_vec(&PumpFunAmmInstruction::CreatePoolMayhem(init.clone())).unwrap()[0], 15);
                (init.base, init.is_mayhem_mode)
            }
            PumpFunAmmInstruction::CreatePoolCashback(init) if raw.len() == 60 => {
                assert_eq!(borsh::to_vec(&init).unwrap(), raw[8..]);
                assert!(!init.is_cashback_coin.0);
                (init.base, init.is_mayhem_mode)
            }
            other => panic!("unexpected creation instruction {other:?}"),
        };
        let (event, event_mode) = match events::unpack(event_raw).unwrap() {
            PumpFunAmmEvent::CreatePoolEventMayhem(event) if event_raw.len() == 342 => {
                assert_eq!(borsh::to_vec(&event).unwrap(), event_raw[16..]);
                (event.base, event.is_mayhem_mode)
            }
            PumpFunAmmEvent::CreatePoolEventV3(event) if event_raw.len() == 352 => {
                assert_eq!(borsh::to_vec(&event).unwrap(), event_raw[16..]);
                (event.base, event.is_mayhem_mode)
            }
            other => panic!("unexpected creation event {other:?}"),
        };
        assert_eq!(event.pool.to_string(), pool);
        assert_eq!(init.coin_creator, event.coin_creator);
        assert_eq!(init.index, event.index);
        assert_eq!(init.base_amount_in, event.base_amount_in);
        assert_eq!(init.quote_amount_in, event.quote_amount_in);
        assert_eq!(mode, event_mode);
    }
}

#[test]
fn mayhem_booleans_must_be_canonical() {
    let mut raw = *include_bytes!("fixtures/create-pool-mayhem.instruction.bin");
    let mut event_raw = *include_bytes!("fixtures/create-pool-mayhem.event.bin");
    raw[58] = 1;
    event_raw[341] = 1;
    assert!(matches!(instructions::unpack(&raw), Ok(PumpFunAmmInstruction::CreatePoolMayhem(i)) if i.is_mayhem_mode));
    assert!(matches!(events::unpack(&event_raw), Ok(PumpFunAmmEvent::CreatePoolEventMayhem(e)) if e.is_mayhem_mode));
    raw[58] = 2;
    event_raw[341] = 2;
    assert!(instructions::unpack(&raw).is_err());
    assert!(events::unpack(&event_raw).is_err());
}
