//! Finalized instruction and event captures from the eleven-account CLMM era.
use hex_literal::hex;
use solana_program::{pubkey, pubkey::Pubkey};
use substreams_solana_idls::raydium::clmm::v3::{
    events::{self, RaydiumClmmEvent},
    historical::create_pool,
    instructions,
};

// Slot 158985423, outer instruction 2.
// https://solscan.io/tx/2YHr7n86iRwbSiSgD97tNQuWqiZvjhw49u88AJrWa846DWGfnfgeCvpxyqe2he1cCFSz2skmuHX9XaT4Qu9dzvXZ
const ORIGINAL: [u8; 24] = hex!("e992d18ecf6840bc6c3b2421894df4500000000000000000");
const ORIGINAL_KEYS: [Pubkey; 11] = [
    pubkey!("57e9WjTwt6S6XJFartPW8GQmGVP9bwz215CYzKvcEgTG"),
    pubkey!("HfERMT5DRA6C1TAqecrJQFpmkf3wsWTMncqnj3RDg5aw"),
    pubkey!("2AXXcN6oN9bBT5owwmTH53C7QHUXvhLeu718Kqt8rvY2"),
    pubkey!("So11111111111111111111111111111111111111112"),
    pubkey!("4k3Dyjzvzp8eMZWUXbBCjEvwSkkk59S5iCNLY3QrkX6R"),
    pubkey!("9Jgp8NpqEDFd5d3RQPfuRY7gMgRFByTNFmi68Ph1yvVb"),
    pubkey!("Be1CFyoPAr8aBGxpvCPD2LD21hdz2vjYNq8EcypnmgGD"),
    pubkey!("DCURDhS5do6w9EytNmFxUNp3kYqXxfkv61Gs7FtLcH5a"),
    pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
    pubkey!("11111111111111111111111111111111"),
    pubkey!("SysvarRent111111111111111111111111111111111"),
];
const ORIGINAL_EVENT: [u8; 190] = hex!(
    "
    195e4b2f7063353f069b8857feab8184fb687f634618c035dac439dc1aeb3b5598a0f0000000000137998ccbf2d0458b
    615cbcc6b1a367c4749e9fef7306622e1b1b58910120bc9a0a00114c6e9ac862623692b2358f4c44e2beb4a0b081b1db
    a0e87cfc4f6b469743736c3b2421894df45000000000000000000ca6ffff7b6562a5f50c099d31ea4b48e1c17c8097a0
    5fb087ebe2dec38852ede55a6aae9e0f94243c58571339a6b1b63df5655d3b7c725a268c5f10bc0d52a51f0e6f7e
"
);

// Slot 203633983, outer instruction 3.
// https://solscan.io/tx/3j5f1qAMxwLTku8w47f4rKXnUnAciqnCYma281dbPswFn8UYY9XPhfjjGP6gqWh9N4R7sq1ndvr8KtfPydMXyeS3
const TIMED: [u8; 32] = hex!("e992d18ecf6840bc97fd46fb10003c2400000000000000000000000000000000");
const TIMED_KEYS: [Pubkey; 11] = [
    pubkey!("7zND8YAtCYehNoa1JrfDLQZi44xJkEuPWK5b4CkiuFpo"),
    pubkey!("E64NGkDLLCdQ2yFNPcavaKptrEgmiQaNykUuLC1Qgwyp"),
    pubkey!("7j4Bq7SkbKEDJ9LjoDVFLbjpDaDxQNZKs8x2CvgcZRAY"),
    pubkey!("bSo13r4TkiE4KumL71LsHTPpL2euBYLFx6h9HP3piy1"),
    pubkey!("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"),
    pubkey!("FHAVSxmj2Es8CiC64eT2KYyuca3SyNfnwefMZFZ6VTqK"),
    pubkey!("AVs9GkaCmJQSu5NMFxM6RBPGzLjPfAGZaZhqj4bKuqEm"),
    pubkey!("7RUm2YDuJzLMi5faW2SkziPV7kdcNQmnkfm5m1dWD6UV"),
    pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
    pubkey!("11111111111111111111111111111111"),
    pubkey!("SysvarRent111111111111111111111111111111111"),
];
const TIMED_EVENT: [u8; 190] = hex!(
    "
    195e4b2f7063353f08d2e970f93c7b3d50191e611acd93aa80a546b45ec965e18b0587155699c8acc6fa7af3bedbad3a
    3d65f36aabc97431b1bbe4c2d2f6e0e47ca60203452f5d613c0063ec1e67b655fab58b0a143b14b4a490c58766955bf2
    d588a993970dab0598d997fd46fb10003c2400000000000000003e67ffffd427a40d69a443eaf24fabe6ea904cc2768f
    cf0aee236cd5301c299062e9ddca8d1e24346c674962705d9c9dd97c2fe46e462f2c2a59940cd05ba4669f8e881e
"
);

#[test]
fn captured_legacy_constructors_bind_both_vaults_and_price() {
    for (data, keys, event, price, open_time) in [
        (ORIGINAL.as_slice(), ORIGINAL_KEYS, ORIGINAL_EVENT, 5_833_372_668_713_515_884, None),
        (TIMED.as_slice(), TIMED_KEYS, TIMED_EVENT, 2_610_961_956_903_255_447, Some(0)),
    ] {
        let init = create_pool(data, &keys).unwrap();
        assert_eq!(init.open_time, open_time);
        assert_eq!(init.sqrt_price_x64, price);
        assert_eq!(init.pool_creator, keys[0]);
        assert_eq!(init.amm_config, keys[1]);
        assert_eq!(init.pool_state, keys[2]);
        assert_eq!(init.observation_state, keys[7]);
        assert_eq!(init.token_program, keys[8]);
        let RaydiumClmmEvent::PoolCreatedEvent(created) = events::unpack(&event).unwrap() else {
            panic!("expected a creation event");
        };
        assert!(init.matches_event(&created));
    }
    // A truncated modern constructor cannot pass its ordinary payload reader.
    assert!(instructions::unpack(&ORIGINAL).is_err());
    assert!(instructions::unpack(&TIMED).is_ok());
}

#[test]
fn reject_other_payload_lengths_discriminators_prices_and_activation() {
    for len in 0..TIMED.len() {
        if len != ORIGINAL.len() {
            assert!(create_pool(&TIMED[..len], &TIMED_KEYS).is_none(), "length {len}");
        }
    }
    let mut extra = TIMED.to_vec();
    extra.push(0);
    assert!(create_pool(&extra, &TIMED_KEYS).is_none());
    for i in (0..8).chain(24..32) {
        let mut data = TIMED;
        data[i] ^= 1;
        assert!(create_pool(&data, &TIMED_KEYS).is_none());
    }
    for price in [0u128, 3_939_943_522_090, 86_367_321_006_760_116_002_434_269, u128::MAX] {
        let mut data = ORIGINAL;
        data[8..].copy_from_slice(&price.to_le_bytes());
        assert!(create_pool(&data, &ORIGINAL_KEYS).is_none());
    }
}

#[test]
fn require_exact_spl_layout_and_canonical_pool_and_vault_addresses() {
    for len in 0..11 {
        assert!(create_pool(&ORIGINAL, &ORIGINAL_KEYS[..len]).is_none());
    }
    let mut extra = TIMED_KEYS.to_vec();
    extra.push(Pubkey::new_unique());
    assert!(create_pool(&TIMED, &extra).is_none());
    extra.push(Pubkey::new_unique());
    assert!(create_pool(&TIMED, &extra).is_none());
    for i in [1, 2, 3, 4, 5, 6, 8, 9, 10] {
        let mut keys = ORIGINAL_KEYS;
        keys[i] = Pubkey::new_unique();
        assert!(create_pool(&ORIGINAL, &keys).is_none(), "key {i}");
    }
    for (a, b) in [(3, 4), (5, 6), (9, 10)] {
        let mut keys = ORIGINAL_KEYS;
        keys.swap(a, b);
        assert!(create_pool(&ORIGINAL, &keys).is_none());
    }
    let mut keys = ORIGINAL_KEYS;
    keys[7] = keys[0];
    assert!(create_pool(&ORIGINAL, &keys).is_none());
}

#[test]
fn reject_unrelated_or_invalid_creation_events() {
    let init = create_pool(&ORIGINAL, &ORIGINAL_KEYS).unwrap();
    for offset in [8, 40, 74, 106, 126, 158] {
        let mut bytes = ORIGINAL_EVENT;
        bytes[offset] ^= 1;
        let RaydiumClmmEvent::PoolCreatedEvent(event) = events::unpack(&bytes).unwrap() else {
            unreachable!();
        };
        assert!(!init.matches_event(&event), "offset {offset}");
    }
    let RaydiumClmmEvent::PoolCreatedEvent(mut event) = events::unpack(&ORIGINAL_EVENT).unwrap() else {
        unreachable!();
    };
    event.tick_spacing = 0;
    assert!(!init.matches_event(&event));
    event.tick_spacing = 10;
    for tick in [-307_201, 307_200] {
        event.tick = tick;
        assert!(!init.matches_event(&event));
    }
}
