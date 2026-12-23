#![cfg(test)]
#![allow(deprecated)]
mod tests {
    use hex_literal::hex;
    use substreams_solana_idls::raydium::launchpad;
    use substreams_solana_idls::raydium::launchpad::{anchor_cpi_event as events, instructions};

    // Slot 484242725, transaction 332, instruction 2 and its pool creation self-CPI (inner 3).
    // https://solscan.io/tx/2h4xSNBTVtuZUNFg5fQkKExfst2su8DQPVkCoa8inxBXaU31yZuXfzgVeK9LFXeyGbjZ5qPHyqrhePGER6uzrvW5
    const PADDED_INIT: [u8; 172] = hex!(
        "25be7ede2c9aab11060d000000436f6d7075746520746f6b656e07000000436f6d707574654500000068747470733a2f
         2f676174657761792e697279732e78797a2f416b3164593731656d44376256476b6a714e6b567a3834326d736d46774e
         43677a61574c624c4b567244566e000080c6a47e8d03000078c5fb51d10200684ce73701000000010000000000000000
         00000000000000000000000000000000000000000000000000000000"
    );
    const POOL_CPI: [u8; 265] = hex!(
        "e445a52e51cb9a1d97d7e20976a173ae0e078cc33ae2617b3410f0a08a9dc85de6e5e26c549bdc710639c6542dc2fc4c
         5556b8fcc34ccb8b11c7e93501a4e982f7c2c5539fbb4af7e0e8a15bf29ecd5175a2d0f2068ed6eccb063fd121614241
         8a053df0e2c4c4fce734794e861dafa6060d000000436f6d7075746520746f6b656e07000000436f6d70757465450000
         0068747470733a2f2f676174657761792e697279732e78797a2f416b3164593731656d44376256476b6a714e6b567a38
         34326d736d46774e43677a61574c624c4b567244566e000080c6a47e8d03000078c5fb51d10200684ce7370100000001
         00000000000000000000000000000000000000000000000000"
    );

    #[test]
    fn token_2022_padded_none_matches_creation_event() {
        let instructions::RaydiumLaunchpadInstruction::InitializeWithToken2022(init) = instructions::unpack(&PADDED_INIT).unwrap() else {
            panic!("expected Token-2022 initialization")
        };
        assert_eq!(init.transfer_fee_extension_param, None);
        assert_eq!(init.base_mint_param.decimals, 6);
        assert_eq!(init.base_mint_param.symbol, "Compute");
        assert_eq!(borsh::to_vec(&init).unwrap(), &PADDED_INIT[8..PADDED_INIT.len() - 10]);

        let events::RaydiumLaunchpadAnchorCpiEvent::PoolCreateEvent(event) = events::unpack(&POOL_CPI).unwrap() else {
            panic!("expected pool creation")
        };
        assert_eq!(event.pool_state.to_string(), "wmPKoBF57teyWi4ytVKwmQiADzef4HrNnzi3zFH9a7D");
        assert_eq!(event.creator.to_string(), "6k8MRsuMG2ZgoyUcGagnF4fMZZdgujq5dQnq7ooPLiE4");
        assert_eq!(event.config.to_string(), "8vChNhMLR5X3YAvHJ4s6PPWo2272eRcCvmhNwmLWkvSZ");
        assert_eq!(event.base_mint_param, init.base_mint_param);
        assert_eq!(event.curve_param, init.curve_param);
        assert_eq!(event.vesting_param, init.vesting_param);
        assert_eq!(event.amm_fee_on, init.amm_fee_on);
    }

    #[test]
    fn token_2022_only_accepts_exact_zero_padding_for_none() {
        let tag = PADDED_INIT.len() - 11;
        let canonical = &PADDED_INIT[..=tag];
        assert_eq!(instructions::unpack(canonical).unwrap(), instructions::unpack(&PADDED_INIT).unwrap());
        for len in 0..PADDED_INIT.len() {
            if len != canonical.len() {
                assert!(instructions::unpack(&PADDED_INIT[..len]).is_err(), "accepted length {len}");
            }
        }
        assert!(instructions::unpack(&[PADDED_INIT.as_slice(), &[0]].concat()).is_err());
        for i in tag + 1..PADDED_INIT.len() {
            let mut nonzero = PADDED_INIT;
            nonzero[i] = 1;
            assert!(instructions::unpack(&nonzero).is_err());
        }
        let mut some = PADDED_INIT;
        some[tag] = 1;
        let instructions::RaydiumLaunchpadInstruction::InitializeWithToken2022(init) = instructions::unpack(&some).unwrap() else {
            panic!("expected Token-2022 initialization")
        };
        assert!(init.transfer_fee_extension_param.is_some());
        assert!(instructions::unpack(&[some.as_slice(), &[0; 10]].concat()).is_err());
        some[tag] = 2;
        assert!(instructions::unpack(&some).is_err());
    }

    #[test]
    fn pool_event_accepts_both_discriminators_with_exact_payload() {
        let mut legacy = POOL_CPI;
        legacy[8..16].copy_from_slice(&hex!("23131bd51524c27b"));
        let expected = events::unpack(&POOL_CPI).unwrap();
        for data in [POOL_CPI, legacy] {
            assert_eq!(events::unpack(&data).unwrap(), expected);
            assert_eq!(events::unpack(&data[8..]).unwrap(), expected);
            assert!(events::unpack(&data[..data.len() - 1]).is_err());
            assert!(events::unpack(&[data.as_slice(), &[0]].concat()).is_err());
        }
        let mut wrong = POOL_CPI;
        wrong[8] ^= 0x80;
        assert!(events::unpack(&wrong).is_err());
    }

    #[test]
    fn unpack_launchpad_trade_event() {
        let bytes = hex!("e445a52e51cb9a1dbddb7fd34ee661eef5e31a347d6c0ffb5c1019f78d2c2244f6c99c6e873d3928bf94d281f65888bf0078c5fb51d10200de740e3ee9cf0300d7af30fc060000005ba7ef1db2a002006c872c7f0f000000577b4148b3a00200f2a5427f0f0000001c69160000000000fcd3512a01000000590e0000000000005f39000000000000de020000000000000000000000000000000001");
        match launchpad::anchor_cpi_event::unpack(&bytes).expect("decode event") {
            launchpad::anchor_cpi_event::RaydiumLaunchpadAnchorCpiEvent::TradeEventV1(event) => {
                assert_eq!(event.pool_state.to_string(), "HYqjiMv2jVE41qMoBDXAE5SEeNcyaEQMaEuVHCuisB4A", "pool_state");
                assert_eq!(event.total_base_sell, 793_100_000_000_000, "total_base_sell");
                assert_eq!(event.virtual_base, 1_073_025_605_596_382, "virtual_base");
                assert_eq!(event.virtual_quote, 30_000_852_951, "virtual_quote");
                assert_eq!(event.real_base_before, 739_636_820_289_371, "real_base_before");
                assert_eq!(event.real_quote_before, 66_558_134_124, "real_quote_before");
                assert_eq!(event.real_base_after, 739_641_825_262_423, "real_base_after");
                assert_eq!(event.real_quote_after, 66_559_583_730, "real_quote_after");
                assert_eq!(event.amount_in, 1_468_700, "amount_in");
                assert_eq!(event.amount_out, 5_004_973_052, "amount_out");
                assert_eq!(event.protocol_fee, 3_673, "protocol_fee");
                assert_eq!(event.platform_fee, 14_687, "platform_fee");
                assert_eq!(event.creator_fee, 734, "creator_fee");
                assert_eq!(event.share_fee, 0, "share_fee");
                assert!(
                    matches!(event.trade_direction, launchpad::anchor_cpi_event::TradeDirection::Buy),
                    "trade_direction"
                );
                assert!(matches!(event.pool_status, launchpad::anchor_cpi_event::PoolStatus::Fund), "pool_status");
                assert!(event.exact_in, "exact_in");
            }
            _ => panic!("Expected TradeEventV1"),
        }
    }

    #[test]
    fn unpack_launchpad_trade_event_2() {
        let bytes = hex!("e445a52e51cb9a1dbddb7fd34ee661ee98f7bd21e067c6d32836f1fedec18b74080417ae1639b740c2ae2cf1ed4d166b0078c5fb51d10200de740e3ee9cf0300d7af30fc06000000bd19242496bc0200960933c61100000035f94e2496bc0200710d33c611000000e80300000000000078df2a000000000003000000000000000a0000000000000000000000000000000000");
        match launchpad::anchor_cpi_event::unpack(&bytes).expect("decode event") {
            launchpad::anchor_cpi_event::RaydiumLaunchpadAnchorCpiEvent::TradeEventV2(event) => {
                assert_eq!(event.pool_state.to_string(), "BJ859ZCoKvCrq6Fv9aJGChHy9UnG7o2ZhLVpsYw8wyPp", "pool_state");
                assert_eq!(event.total_base_sell, 793_100_000_000_000, "total_base_sell");
                assert_eq!(event.virtual_base, 1_073_025_605_596_382, "virtual_base");
                assert_eq!(event.virtual_quote, 30_000_852_951, "virtual_quote");
                assert_eq!(event.real_base_before, 770_302_990_883_261, "real_base_before");
                assert_eq!(event.real_quote_before, 76_339_677_590, "real_quote_before");
                assert_eq!(event.real_base_after, 770_302_993_692_981, "real_base_after");
                assert_eq!(event.real_quote_after, 76_339_678_577, "real_quote_after");
                assert_eq!(event.amount_in, 1_000, "amount_in");
                assert_eq!(event.amount_out, 2_809_720, "amount_out");
                assert_eq!(event.protocol_fee, 3, "protocol_fee");
                assert_eq!(event.platform_fee, 10, "platform_fee");
                assert_eq!(event.share_fee, 0, "share_fee");
                assert!(
                    matches!(event.trade_direction, launchpad::anchor_cpi_event::TradeDirection::Buy),
                    "trade_direction"
                );
                assert!(matches!(event.pool_status, launchpad::anchor_cpi_event::PoolStatus::Fund), "pool_status");
            }
            _ => panic!("Expected TradeEventV2"),
        }
    }

    #[test]
    fn instruction_sell_exact_in() {
        // https://solscan.io/tx/2Yy4JHRCZbxfupUJymVwMnvGmvfcZHFewJAtbBQFzqB1BLxK2cyYFXB7qFQdR9rL6EhjUKUXrtYE7FwfHXWU1JFj
        let bytes = hex!("9527de9bd37c981af1e1139f101c00002c3cd31f000000000000000000000000");

        match launchpad::instructions::unpack(&bytes).expect("decode instruction") {
            launchpad::instructions::RaydiumLaunchpadInstruction::SellExactIn(ix) => {
                assert_eq!(
                    ix,
                    launchpad::instructions::SellExactInInstruction {
                        amount_in: 30_857_713_934_833,
                        minimum_amount_out: 533_937_196,
                        share_fee_rate: 0,
                    }
                );
            }
            _ => panic!("Expected a SellExactIn instruction"),
        }
    }
}
