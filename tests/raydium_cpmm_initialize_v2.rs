//! Finalized slot 481480850, transaction 215, instruction 5. The resolved
//! accounts include lookup table entries. Provenance in docs/pool-initialization.md.
use hex_literal::hex;
use sha2::{Digest, Sha256};
use solana_program::pubkey;
use substreams_solana::pb::sf::solana::r#type::v1 as pb;
use substreams_solana_idls::raydium::cpmm::{
    accounts::get_initialize_v2_accounts,
    instructions::{self, unpack_initialize_v2, CreatorFeeOn},
    PROGRAM_ID,
};

const DATA: [u8; 34] = hex!("4399af27da102620006c2f561d00000000c0444a547f000000000000000000000101");

#[test]
fn exact_option_and_creator_fee_enum() {
    assert_eq!(&Sha256::digest(b"global:initialize_v2")[..8], instructions::INITIALIZE_V2);
    let init = unpack_initialize_v2(&DATA).unwrap();
    assert_eq!(init.init_amount_0, 126_000_000_000);
    assert_eq!(init.init_amount_1, 140_000_000_000_000);
    assert_eq!(init.open_time, 0);
    assert_eq!(init.creator_fee_on, Some(CreatorFeeOn::OnlyToken0));
    assert_eq!(borsh::to_vec(&init).unwrap(), DATA[8..]);
    for n in 0..DATA.len() {
        assert!(unpack_initialize_v2(&DATA[..n]).is_err());
    }
    let mut data = DATA;
    for (byte, side) in [(0, CreatorFeeOn::BothToken), (2, CreatorFeeOn::OnlyToken1)] {
        data[33] = byte;
        assert_eq!(unpack_initialize_v2(&data).unwrap().creator_fee_on, Some(side));
    }
    data[33] = 3;
    assert!(unpack_initialize_v2(&data).is_err());
    data[32] = 2;
    assert!(unpack_initialize_v2(&data[..33]).is_err());
    data[32] = 0;
    assert_eq!(unpack_initialize_v2(&data[..33]).unwrap().creator_fee_on, None);
    assert!(unpack_initialize_v2(&data).is_err());
    assert!(unpack_initialize_v2(&[&DATA[..], &[0]].concat()).is_err());
    data[..8].copy_from_slice(&instructions::INITIALIZE_WITH_PERMISSION);
    assert!(unpack_initialize_v2(&data[..33]).is_err());
    assert!(instructions::unpack(&DATA).is_err());
}

#[test]
fn binds_canonical_pdas_and_preserves_required_prefix() {
    let accounts = [
        pubkey!("H2ZjeK4s2F2nsNLzHrMSQqD8CLbXNV4JBzdkp8WEim5T"),
        pubkey!("2LUhdN19zFJU7fUjWyRB5CfHmGSsA32NhL7qHmNj2rnB"),
        pubkey!("GpMZbSM2GgvTKHJirzeGfMFoaZ8UR2X7F4v8vHTvxFbL"),
        pubkey!("F1r3oqnaeTEAqgRrsyyZEnhexf8nQWtQhyhKwgdMpHNe"),
        pubkey!("So11111111111111111111111111111111111111112"),
        pubkey!("jnBQ9iMRbJDWWTTXQYGy6tsDMb3pqkrvtnC8xMjSRAY"),
        pubkey!("63fMLQwp4NH2ktd1rpi5YuYK7cqmg3gCeH8zKRCyAKqA"),
        pubkey!("FnRg8fFyo5D1XyxZq7EAJBf7fbKDLcRrvayuyLugN4Bp"),
        pubkey!("65FWpYUXknWSDpUeQ9qkHs1YykMJ8v9pphLYVNWZM5Q7"),
        pubkey!("EnpVXzLUYw6dvM531CbHUS8sDq6zDqm99UBsE7xuN8xF"),
        pubkey!("8Huo5HBm7sati2aw61Ky9w8PBJsnWrpipjxboTTW3gPG"),
        pubkey!("CuUumQauY2MKLKzf1EemayTQKEWfGdgRXMQ8fakgYqtT"),
        pubkey!("DNXgeM9EiiaAbaWvwjHj9fQQLAX5ZsfHyvmYUNRAdNC8"),
        pubkey!("5h7b5HMoYMjcxZvyDKjnpz6DkReqbKNaSbJfxT4TTBAE"),
        pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
        pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
        pubkey!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"),
        pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"),
        pubkey!("11111111111111111111111111111111"),
    ];
    let transaction = |keys: Vec<Vec<u8>>| pb::ConfirmedTransaction {
        transaction: pb::Transaction {
            message: pb::Message {
                instructions: vec![pb::CompiledInstruction {
                    program_id_index: 0,
                    accounts: (1..=keys.len() as u8).collect(),
                    data: DATA.to_vec(),
                }],
                account_keys: std::iter::once(PROGRAM_ID.to_vec()).chain(keys).collect(),
                ..Default::default()
            }
            .into(),
            ..Default::default()
        }
        .into(),
        ..Default::default()
    };
    let decode = |tx: &pb::ConfirmedTransaction| get_initialize_v2_accounts(&tx.walk_instructions().next().unwrap());
    let keys: Vec<_> = accounts.iter().map(|k| k.to_bytes().to_vec()).collect();
    let a = decode(&transaction(keys.clone())).unwrap();
    assert!(a.is_canonical());
    assert_eq!(a.creator, accounts[0]);
    assert_eq!(a.pool_state, accounts[3]);
    assert_eq!(borsh::to_vec(&a).unwrap(), keys.concat());
    for i in 0..19 {
        assert!(decode(&transaction(keys[..i].to_vec())).is_err());
        let mut bad = keys.clone();
        bad[i].pop();
        assert!(decode(&transaction(bad)).is_err());
    }
    for i in [1, 2, 3, 4, 5, 6, 10, 11, 12, 13, 14, 15, 16, 17, 18] {
        let mut bad = keys.clone();
        bad[i][0] ^= 1;
        assert!(!decode(&transaction(bad)).unwrap().is_canonical());
    }
    let mut extended = keys;
    extended.push(vec![1; 32]);
    assert_eq!(decode(&transaction(extended)).unwrap(), a);
}
