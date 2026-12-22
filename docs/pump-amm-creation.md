# Pump AMM creation layouts

`pumpfun::amm::instructions::unpack` and `events::unpack` support historical
V2, cashback and current creation layouts with the same on-chain discriminators.
The cashback and V3 variants preserve the V2 fields in a public `base` member
and expose each additional argument.

The current layout follows the official Pump IDL at
[pump-public-docs commit 8cda1fa](https://github.com/pump-fun/pump-public-docs/blob/8cda1fa30ea658b20909d8aedf002047119388d2/idl/pump_amm.json),
Git blob `d907b16a91f035aeb3c3182bfa0972a91bf23a86` (observed 2026-10-26).
`OptionBool` is a one-field `bool` tuple struct and `OptionU64` a one-field `u64`
tuple struct. Neither is a Borsh option, so neither carries an option tag.

| Decoder result | Total bytes including discriminator(s) | Added fields after V2 |
| --- | --- | --- |
| `CreatePoolV2` | 58 | Existing fields, unchanged |
| `CreatePoolCashback` | 60 | `is_mayhem_mode`, `is_cashback_coin` |
| `CreatePoolV3` | 70 | `is_mayhem_mode`, `is_cashback_coin`, `creator_fee_bps`, `can_edit_creator_fee`, `is_holder_reward` |
| `CreatePoolEventV2` | 341 | Existing fields, unchanged |
| `CreatePoolEventV3` | 352 | `is_mayhem_mode`, `creator_fee_bps`, `can_edit_creator_fee`, `is_holder_reward` |

The exact supported payload lengths select variants. Other lengths, invalid
Borsh booleans and V1 creation fail. A current instruction truncated to a
complete historical length can be valid under that older layout. Only use
complete transaction bytes. Appending `CreatePoolCashback` after `CreatePoolV3`
preserves previous Borsh enum numbers. Exhaustive Rust matches need a new arm.
Swap decoders, account layouts and existing creation structs are unchanged.

## Captured mainnet evidence

The four V2 and current payload files in `tests/pumpfun/fixtures/` were
extracted without modifying bytes from complete successful transactions fetched
from `https://api.mainnet-beta.solana.com` using `getBlock` on 2026-10-26,
with `encoding: json`, `transactionDetails: full`,
`maxSupportedTransactionVersion: 1`, and `commitment: finalized`.
The instruction is the `create_pool`
invocation and the event is its `CreatePoolEvent` self-CPI, with both Anchor
prefixes intact. No keys or private API credentials were used.

| Layout | Slot / full-block transaction index | Transaction signature |
| --- | --- | --- |
| V2 | 349999876 / 1546 | `5rg7xHWAG6jDohDMbHEboHw3z7tDpoXdiLWRMTQ9fcFEWKEMBUE9nuyJvssA6xA3ZfV8b1ppGPreC5UzXtBX5omX` |
| Current | 461766718 / 62 | `4kEbHbpER2yoxyjFz5Gf9UxQTckXEFMcbqZTcRbVEXCZhJssSYXCpZrqfBFCpeFoQgw77w36zox7iKf2YtzU6uBb` |

Tests require nonempty typed results, matching initialization/event fields and
an exact Borsh payload roundtrip. They pin current option-wrapper values, reject
invalid lengths/booleans/discriminators, and retain V2 output type and enum
serialization. Raw-byte decoding does not itself prove transaction commitment;
consumers must check the transaction and invocation evidence.

Fixture integrity (SHA-256):

| File | SHA-256 |
| --- | --- |
| `create-pool-current.event.bin` | `7c391f01f499a33600b5eacb8a937c1b58c794253eb81d062f70bb2abcbe8eb9` |
| `create-pool-current.instruction.bin` | `96142772feea27ae7c4badf50e64687d52887975469b264d5643f9b77ab63fe9` |
| `create-pool-v2.event.bin` | `eb930a38c53730dba3b84b97042a058fd8cc58f9715440f2c0338d93d1dfe450` |
| `create-pool-v2.instruction.bin` | `9e1479bd2c4d9e7297cc741fa28ce8a5ef92bd445ffdac0ee0b103178ce65b83` |

## Historical cashback arguments observed with the current event

The 60-byte `CreatePoolCashback` variant follows the official
[July 2026 creation instruction](https://github.com/pump-fun/pump-public-docs/blob/2c22246b670812e2392e5f94b9543f500d6c9e15/idl/pump_amm.json#L2500-L2530).
The 52-byte payload combines the 50-byte V2 body with `is_mayhem_mode` (bool)
and `is_cashback_coin` ([OptionBool](https://github.com/pump-fun/pump-public-docs/blob/2c22246b670812e2392e5f94b9543f500d6c9e15/idl/pump_amm.json#L6819-L6826),
a tuple struct holding a single bool). It contains no creator fee, edit permission
or holder-reward argument. Treat those as absent in the instruction.
The captured self-CPI uses the [352-byte V3 event](https://github.com/pump-fun/pump-public-docs/blob/8cda1fa30ea658b20909d8aedf002047119388d2/idl/pump_amm.json#L7879-L7980).
This event carries its own fee and reward data but no cashback flag. It requires
its own complete event decode. The historical event with only the additional
mode flag is outside this extension.

Previously the strict V2 branch rejected the 60-byte instruction because of
two trailing bytes. Before admitting a pool, verify the program, immediate
parent-child link, successful ancestry, shared arguments, accounts and event.

The unchanged mainnet instruction and event fixtures came from slot 483840623,
block transaction index 323, outer instruction 5, inner instruction 21,
signature `5NmuL7PWbYugVhHGRUuQQ8CVZZvVxvNafpMjwH7GKxhJHijXsdtSzttB77k7e5Hv5M4begMhxhyaQjwdmonADiPq`.
Both instructions were successful and the self-CPI's immediate parent was
the creation instruction. Capture used a finalized Solana Firehose block.
The original block payload SHA-256 was
`318ece301b8824e16855b837af4c74cbd0fb46874f92cb3e2627662a4405c316`.

| Fixture | Bytes | SHA-256 |
| --- | ---: | --- |
| `create-pool-cashback.instruction.bin` | 60 | `d94f39a82f8b910c0cfd837d86ca16efff994f7819ac177b79c6bfd03c87516f` |
| `create-pool-cashback.event.bin` | 352 | `79d2dc250c1208a36df69f2b006bf0423f6f753b1018b81d3314377db793cf7b` |
