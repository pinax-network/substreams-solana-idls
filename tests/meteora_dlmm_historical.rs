//! Finalized initializer and event bytes with the original resolved keys.
//! Only those two instructions are reproduced. Signers, other invocations
//! and transaction execution are independently checked in the consumer.
use base64::{engine::general_purpose::STANDARD, Engine};
use solana_program::pubkey::Pubkey;
use substreams_solana::pb::sf::solana::r#type::v1 as pb;
use substreams_solana_idls::meteora::dlmm::{
    anchor_cpi_event::unpack_lb_pair_create,
    historical::{self, PoolInitialization},
    instructions, PROGRAM_ID,
};

#[derive(Clone)]
struct Capture {
    slot: u64,
    keys: Vec<Pubkey>,
    data: Vec<u8>,
    event: pb::InnerInstruction,
}

fn captures() -> Vec<Capture> {
    let mut rows = vec![];
    for line in include_str!("fixtures/pool-initialization/meteora-dlmm-historical.txt").lines().skip(1) {
        let mut fields = line.split_ascii_whitespace();
        let slot = fields.next().unwrap().parse().unwrap();
        let data = STANDARD.decode(fields.nth(3).unwrap()).unwrap();
        let event = STANDARD.decode(fields.next().unwrap()).unwrap();
        let keys: Vec<Pubkey> = fields.map(|v| v.parse().unwrap()).collect();
        rows.push(Capture {
            slot,
            data,
            event: pb::InnerInstruction {
                program_id_index: 0,
                accounts: vec![keys.len() as u8 - 1],
                data: event,
                stack_height: Some(2),
            },
            keys,
        });
    }
    assert_eq!(rows.len(), 7);
    rows
}

impl Capture {
    fn transaction(&self) -> pb::ConfirmedTransaction {
        let mut account_keys = vec![PROGRAM_ID.to_vec()];
        account_keys.extend(self.keys.iter().map(|k| k.to_bytes().to_vec()));
        pb::ConfirmedTransaction {
            transaction: pb::Transaction {
                message: pb::Message {
                    account_keys,
                    instructions: vec![pb::CompiledInstruction {
                        program_id_index: 0,
                        accounts: (1..=self.keys.len() as u8).collect(),
                        data: self.data.clone(),
                    }],
                    ..Default::default()
                }
                .into(),
                ..Default::default()
            }
            .into(),
            meta: pb::TransactionStatusMeta {
                inner_instructions: vec![pb::InnerInstructions {
                    index: 0,
                    instructions: vec![self.event.clone()],
                }],
                ..Default::default()
            }
            .into(),
        }
    }

    fn decode(&self) -> Option<PoolInitialization> {
        let tx = self.transaction();
        let mut views = tx.walk_instructions();
        let initializer = views.next()?;
        let event = views.next()?;
        historical::decode(&initializer, &event)
    }

    fn rejects(&self, change: impl FnOnce(&mut Self)) {
        let mut modified = self.clone();
        change(&mut modified);
        assert!(modified.decode().is_none(), "slot {}", self.slot);
    }
}

#[test]
fn seven_captured_pairs_preserve_mint_order_and_custody() {
    for c in captures() {
        let pool = c.decode().unwrap_or_else(|| panic!("slot {}", c.slot));
        let n = c.keys.len();
        let permission = matches!(n, 14 | 15);
        let start = usize::from(permission);
        let a = &c.keys[start..];
        let parsed = unpack_lb_pair_create(&c.event.data).unwrap();
        assert_eq!(pool.bin_step, parsed.bin_step);
        assert_eq!(pool.lb_pair, a[0]);
        assert_eq!([pool.token_mint_x, pool.token_mint_y], a[2..4]);
        assert_eq!([pool.reserve_x, pool.reserve_y], a[4..6]);
        assert_eq!(pool.oracle, a[6]);
        assert_eq!(pool.base, permission.then_some(c.keys[0]));
        if n == 17 {
            assert_eq!(pool.funder, c.keys[8]);
            assert_eq!([pool.token_program_x, pool.token_program_y], c.keys[11..13]);
            assert!(instructions::unpack(&c.data).is_err());
        } else {
            assert_eq!(pool.funder, c.keys[n - 6]);
            assert_eq!([pool.token_program_x, pool.token_program_y], [c.keys[n - 5]; 2]);
            assert_eq!(instructions::unpack(&c.data).is_ok(), !permission);
        }
    }
}

#[test]
fn reject_wrong_account_shape_program_or_pda() {
    for c in captures() {
        for i in 0..c.keys.len() {
            c.rejects(|bad| {
                bad.keys.remove(i);
                bad.event.accounts[0] -= 1;
            });
            // Legacy funders are checked against the actual signer and
            // allocation in the transaction layer, not derived addresses.
            if c.keys.len() == 17 || i != c.keys.len() - 6 {
                c.rejects(|bad| bad.keys[i] = Pubkey::new_unique());
            }
        }
        c.rejects(|bad| bad.keys.push(Pubkey::new_unique()));
        let mut tx = c.transaction();
        tx.transaction.as_option_mut().unwrap().message.as_option_mut().unwrap().instructions[0].program_id_index = 1;
        let mut views = tx.walk_instructions();
        assert!(historical::decode(&views.next().unwrap(), &views.next().unwrap()).is_none());
    }
}

#[test]
fn reject_bad_event_envelope_fields_or_parent() {
    for c in captures() {
        for index in 0..114 {
            c.rejects(|bad| bad.event.data[index] ^= 1);
        }
        c.rejects(|bad| bad.event.data.truncate(113));
        c.rejects(|bad| bad.event.data.push(0));
        c.rejects(|bad| bad.event.stack_height = Some(3));
        c.rejects(|bad| bad.event.stack_height = None);
        c.rejects(|bad| bad.event.program_id_index = 1);
        c.rejects(|bad| bad.event.accounts = vec![1]);
        c.rejects(|bad| bad.event.accounts.push(1));
        let first = c.transaction();
        let other = c.transaction();
        let root = first.walk_instructions().next().unwrap();
        let unrelated = other.walk_instructions().nth(1).unwrap();
        assert!(historical::decode(&root, &unrelated).is_none());
    }
}

#[test]
fn reject_unobserved_suffixes_and_malformed_arguments() {
    for c in captures() {
        for len in 0..c.data.len() {
            c.rejects(|bad| bad.data.truncate(len));
        }
        for i in 0..8 {
            c.rejects(|bad| bad.data[i] ^= 1);
        }
        c.rejects(|bad| bad.data.push(0));
        c.rejects(|bad| bad.data[12] ^= 1);
        if c.keys.len() == 17 {
            let prefix = if c.data[18] == 0 { 83 } else { 91 };
            assert!(instructions::unpack(&c.data[..prefix]).is_ok());
            for offset in 16..=18 {
                c.rejects(|bad| bad.data[offset] = 2);
            }
            for i in prefix - 64..c.data.len() {
                c.rejects(|bad| bad.data[i] ^= 1);
            }
        } else if c.keys.len() == 14 {
            c.rejects(|bad| bad.data[8..12].copy_from_slice(&i32::MAX.to_le_bytes()));
            c.rejects(|bad| bad.data[14..16].fill(0));
            c.rejects(|bad| bad.data[32] = 2);
        }
    }
}
