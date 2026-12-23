//! Mainnet instruction bytes with account order and program tails preserved.
//! Unrelated key values are synthetic so role assertions compare distinct keys.
use base64::{engine::general_purpose::STANDARD, Engine};
use sha2::{Digest, Sha256};
use solana_program::{pubkey, pubkey::Pubkey, sysvar::rent};
use substreams_solana::pb::sf::solana::r#type::v1 as pb;
use substreams_solana_idls::{
    meteora::amm::{self, initialization, instructions as ix},
    spl::token,
};

const VAULT: Pubkey = pubkey!("24Uqj9JCLxUeoC3hGfh5W3s9FM9uCHDS2SG3LYwBpyTi");
const TOKEN: Pubkey = Pubkey::new_from_array(token::PROGRAM_ID);
const ATA: Pubkey = pubkey!("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");
const METADATA: Pubkey = pubkey!("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");
const STAKE: Pubkey = pubkey!("Jito4APyf642JPZPx3hGc6WWJ8zPKtRbRs4P815Awbb");
const SYSTEM: Pubkey = Pubkey::new_from_array([0; 32]);

fn keys(prefix: u8, tail: &[Pubkey]) -> Vec<Pubkey> {
    (1..=prefix).map(|v| Pubkey::new_from_array([v; 32])).chain(tail.iter().copied()).collect()
}

fn decode(program: [u8; 32], data: &[u8], accounts: &[Pubkey]) -> Option<initialization::PoolInitialization> {
    let mut account_keys = vec![program.to_vec()];
    account_keys.extend(accounts.iter().map(|k| k.to_bytes().to_vec()));
    let tx = pb::ConfirmedTransaction {
        transaction: pb::Transaction {
            message: pb::Message {
                account_keys,
                instructions: vec![pb::CompiledInstruction {
                    program_id_index: 0,
                    accounts: (1..=accounts.len() as u8).collect(),
                    data: data.to_vec(),
                }],
                ..Default::default()
            }
            .into(),
            ..Default::default()
        }
        .into(),
        ..Default::default()
    };
    let view = tx.walk_instructions().next().unwrap();
    initialization::decode(&view)
}

fn check(encoded: &str, accounts: &[Pubkey], mint: usize, vault: Option<usize>) {
    let mut data = STANDARD.decode(encoded).unwrap();
    let result = decode(amm::PROGRAM_ID, &data, accounts).unwrap();
    assert_eq!(result.pool, accounts[0]);
    assert_eq!(result.token_a_mint, accounts[mint]);
    assert_eq!(result.token_b_mint, accounts[mint + 1]);
    assert_eq!(result.a_token_vault, vault.map(|i| accounts[i]));
    assert_eq!(result.b_token_vault, vault.map(|i| accounts[i + 1]));
    assert_eq!(result.token_program, TOKEN);
    assert!(decode([255; 32], &data, accounts).is_none());
    for end in 0..data.len() {
        assert!(decode(amm::PROGRAM_ID, &data[..end], accounts).is_none(), "short data at {end}");
    }
    for end in 0..accounts.len() {
        assert!(decode(amm::PROGRAM_ID, &data, &accounts[..end]).is_none(), "short accounts at {end}");
    }
    let mut bad = accounts.to_vec();
    let vault = bad.iter().position(|k| *k == VAULT).unwrap();
    bad[vault] = ATA;
    assert!(decode(amm::PROGRAM_ID, &data, &bad).is_none());
    data.push(0);
    assert!(decode(amm::PROGRAM_ID, &data, accounts).is_none());
}

#[test]
fn original_initialize_has_an_invariant_and_two_stable_curve_revisions() {
    let accounts = keys(19, &[rent::ID, VAULT, TOKEN, SYSTEM]);
    // Slots 141529664 (stable), 141530722 (constant product), 174474719 (stable plus amp timestamp).
    for data in [
        "r69tHw2Ym+0ByAAAAAAAAAABAAAAAAAAAAEAAAAAAAAABgAAAAAAAAAAAAAAAAAAAAAAAOH1BQAAAAAA4fUFAAAAAADC6wsAAAAA",
        "r69tHw2Ym+0A0F0VBAAAAAAAlDV3AAAAALAwEBYAAAAA",
        "r69tHw2Ym+0ByAAAAAAAAAABAAAAAAAAAAEAAAAAAAAACQAAAAAAAAAAAAAAAAAAAAABAAAAAAAAAAAAlDV3AAAAAACUNXcAAAAADfEi+QAAAAA=",
    ] {
        check(data, &accounts, 2, Some(6));
    }
}

#[test]
fn permissioned_layouts_cannot_be_selected_by_count_alone() {
    // Slots 191469818 and 252226610 both have 25 accounts. Only the first supplies token custody.
    let with_deposit = "TVWynTIw1H4ByAAAAAAAAAABAAAAAAAAAAEAAAAAAAAACQAAAAAAAAAAAAAAAAAAAAADAAAAAAAAAAAAypo7AAAAAPDLvjkAAAAA";
    let with_metadata = "TVWynTIw1H4B6AMAAAAAAAABAAAAAAAAAAEAAAAAAAAACQAAAAAAAAAAAAAAAAAAAAADAAAAAAAAAAA=";
    let deposits = keys(19, &[rent::ID, VAULT, TOKEN, ATA, SYSTEM, STAKE]);
    let metadata = keys(17, &[rent::ID, Pubkey::new_unique(), METADATA, VAULT, TOKEN, ATA, SYSTEM, STAKE]);
    check(with_deposit, &deposits, 2, Some(6));
    check(with_metadata, &metadata, 2, None);
    assert!(decode(amm::PROGRAM_ID, &STANDARD.decode(with_deposit).unwrap(), &metadata).is_none());
    assert!(decode(amm::PROGRAM_ID, &STANDARD.decode(with_metadata).unwrap(), &deposits).is_none());
    // Slots 201788038 and 231094032 have no metadata or token custody.
    let mut old = keys(17, &[rent::ID, VAULT, TOKEN, ATA, SYSTEM]);
    check("TVWynTIw1H4A", &old, 2, None);
    old.push(STAKE);
    check(
        "TVWynTIw1H4ByAAAAAAAAAABAAAAAAAAAAEAAAAAAAAACQAAAAAAAAAAAAAAAAAAAAADAAAAAAAAAAA=",
        &old,
        2,
        None,
    );
}

#[test]
fn pre_metadata_and_config_initializers_preserve_ordered_mints() {
    let old = keys(19, &[rent::ID, VAULT, TOKEN, ATA, SYSTEM]);
    // Slots 188919960 (permissionless) and 197165054 (fee tier).
    check(
        "dq0pna1IYWcBZAAAAAAAAAABAAAAAAAAAOgDAAAAAAAACQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAlpgAAAAAABAnAAAAAAAA",
        &old,
        2,
        Some(6),
    );
    check("BodEk+VSqXEAGQAAAAAAAABfgwYAAAAAAI5wAQAAAAAA", &old, 2, Some(6));
    let modern = keys(19, &[rent::ID, Pubkey::new_unique(), METADATA, VAULT, TOKEN, ATA, SYSTEM]);
    // Slots 241741941, 280017595, 294465769 and 295968141. Config occupies index 1.
    check("BodEk+VSqXEAGQAAAAAAAABAS0wAAAAAAABTBwAAAAAA", &modern, 2, Some(6));
    check("B6aKq86r7PQMg/hgewoBAJi+nikUAAAA", &modern, 3, Some(7));
    check("MJXcgj0LCbLADhYCAAAAAI5wTAAAAAAAAA==", &modern, 3, Some(7));
    check("MJXcgj0LCbIAQHoQ81oAAAAw7326AgAAAQDEEGcAAAAA", &modern, 3, Some(7));
}

#[test]
fn anchor_selectors_and_previous_idl_aliases_decode_the_same_typed_arguments() {
    let cases = [
        (ix::INITIALIZE_PERMISSIONED_POOL, "initialize_permissioned_pool", 1),
        (ix::INITIALIZE_PERMISSIONLESS_POOL, "initialize_permissionless_pool", 17),
        (
            ix::INITIALIZE_PERMISSIONLESS_POOL_WITH_FEE_TIER,
            "initialize_permissionless_pool_with_fee_tier",
            25,
        ),
        (
            ix::INITIALIZE_PERMISSIONLESS_CONSTANT_PRODUCT_POOL_WITH_CONFIG,
            "initialize_permissionless_constant_product_pool_with_config",
            16,
        ),
        (
            ix::INITIALIZE_PERMISSIONLESS_CONSTANT_PRODUCT_POOL_WITH_CONFIG2,
            "initialize_permissionless_constant_product_pool_with_config2",
            17,
        ),
        (
            ix::INITIALIZE_CUSTOMIZABLE_PERMISSIONLESS_CONSTANT_PRODUCT_POOL,
            "initialize_customizable_permissionless_constant_product_pool",
            113,
        ),
    ];
    for (selector, name, length) in cases {
        assert_eq!(selector, Sha256::digest(format!("global:{name}"))[..8]);
        let mut camel = String::from("global:initialize");
        for part in name.split('_').skip(1) {
            camel.push_str(&part[..1].to_uppercase());
            camel.push_str(&part[1..]);
        }
        let mut data = selector.to_vec();
        data.resize(8 + length, 0);
        let expected = ix::unpack(&data).unwrap();
        data[..8].copy_from_slice(&Sha256::digest(camel)[..8]);
        assert_eq!(ix::unpack(&data).unwrap(), expected);
    }
}
