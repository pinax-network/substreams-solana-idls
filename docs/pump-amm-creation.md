# Pump AMM creation layouts

`pumpfun::amm::instructions::unpack` and `events::unpack` support historical
V1, V2, Mayhem, cashback and current creation layouts with the same on-chain
discriminators. The Mayhem, cashback and V3 variants preserve the V2 fields
in a public `base` member and expose each additional argument.

The current layout follows the official Pump IDL at
[pump-public-docs commit 8cda1fa](https://github.com/pump-fun/pump-public-docs/blob/8cda1fa30ea658b20909d8aedf002047119388d2/idl/pump_amm.json),
Git blob `d907b16a91f035aeb3c3182bfa0972a91bf23a86` (observed 2026-10-26).
`OptionBool` is a one-field `bool` tuple struct and `OptionU64` a one-field `u64`
tuple struct. Neither is a Borsh option, so neither carries an option tag.

| Decoder result | Total bytes including discriminator(s) | Differences from V2 |
| --- | --- | --- |
| `CreatePoolV1` | 26 | No `coin_creator` |
| `CreatePoolV2` | 58 | Existing fields, unchanged |
| `CreatePoolMayhem` | 59 | `is_mayhem_mode` |
| `CreatePoolCashback` | 60 | `is_mayhem_mode`, `is_cashback_coin` |
| `CreatePoolV3` | 70 | `is_mayhem_mode`, `is_cashback_coin`, `creator_fee_bps`, `can_edit_creator_fee`, `is_holder_reward` |
| `CreatePoolEventV1` | 309 | No `coin_creator` |
| `CreatePoolEventV2` | 341 | Existing fields, unchanged |
| `CreatePoolEventMayhem` | 342 | `is_mayhem_mode` |
| `CreatePoolEventV3` | 352 | `is_mayhem_mode`, `creator_fee_bps`, `can_edit_creator_fee`, `is_holder_reward` |

The decoders reject unsupported lengths and invalid Borsh booleans. Use
complete transaction bytes. A truncated instruction or event can look like a
complete older layout. The new Mayhem variants are appended to preserve prior
Borsh instruction enum numbers. Exhaustive Rust matches must handle the new
variants. Swap decoders, account layouts and existing creation structs are
unchanged.

The observed instruction/event pairs in bytes are `26/309`, `58/341`,
`59/342`, `59/352`, `60/342`, `60/352` and `70/352`. Decode both sides
independently. Verify the program, successful invocation and ancestors,
direct self-CPI, shared arguments and account identities before recording
a pool. Do not infer missing fee or reward fields from another layout.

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
its own complete event decode. The historical 342-byte event also appears
with these arguments.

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

## Historical V1 and Mayhem captures

The [April 2025 instruction](https://github.com/pump-fun/pump-public-docs/blob/df5013e0f9253aa8039300964f1e0076da90c83d/idl/pump_amm.json#L606-L621)
and [event](https://github.com/pump-fun/pump-public-docs/blob/df5013e0f9253aa8039300964f1e0076da90c83d/idl/pump_amm.json#L1724-L1810)
predate `coin_creator`. The event's pool creator must still match the
initialization account. The [January 2026 instruction](https://github.com/pump-fun/pump-public-docs/blob/f0ef005c386adeeb783c27fdcc4ddd9d49b255c5/idl/pump_amm.json#L2070-L2091)
and [event](https://github.com/pump-fun/pump-public-docs/blob/f0ef005c386adeeb783c27fdcc4ddd9d49b255c5/idl/pump_amm.json#L4903-L4994)
each add one mode boolean to V2. The [July 2026 event](https://github.com/pump-fun/pump-public-docs/blob/2c22246b670812e2392e5f94b9543f500d6c9e15/idl/pump_amm.json#L6277-L6368)
retains that format, without cashback.

These fixtures preserve the instruction and direct self-CPI payloads from
successful mainnet transactions in finalized Firehose blocks. Positions are
zero-based. An `outer` initializer is the top-level instruction itself.
Inner positions are relative to that outer instruction's inner list.

| Fixture | Instruction / event bytes | Slot / transaction | Outer / initializer / event | Signature |
| --- | --- | --- | --- | --- |
| `v1` | 26 / 309 | 322675093 / 342 | 7 / outer / 11 | `MX466j3GBM9VMSqsdooxqKUtLw3zgm3tU7HM4jZch5Jxu9r1f3Qt7V81vZRv5TeQ1vS3vx9BEyrjh3zhWCn7Jpd` |
| `mayhem` | 59 / 342 | 380615971 / 625 | 2 / 22 / 34 | `2a6AnoahKDRe1F4oQNaHaHtzVBUptPxW3EonXAAfQ7mWC4AKbCKFfEMS4q1UBjoPkdird7sw3QSzgh6bs7jM8X8h` |
| `cashback-mayhem` | 60 / 342 | 399830979 / 1243 | 2 / 22 / 34 | `4GRRg1LGFL2KaSz2Mya7svcbepgn2scazJpGiy84a5CvKrbCNoV12da1JeukvQM2CAUQGJKHFHdizj55ERfwDcag` |
| `mayhem-current` | 59 / 352 | 483232010 / 4 | 7 / outer / 11 | `2T4k1ZTw3eiPsjHcnCx61CCf9H8u8ttqctaPufQA9nfgWfn6ANbj4dMPnY8qP1Ecn1hqvUi5mCxJFycCiqwNDqA` |

| File | SHA-256 |
| --- | --- |
| `create-pool-v1.instruction.bin` | `b6a4a24e8787be55acf6d037992260c422b0bb9b21e229f3f5e56967c0d2cb57` |
| `create-pool-v1.event.bin` | `e8953f41bce5ab40c880c21c5718c604c462cac73f21da44bd3ed96d9abf172d` |
| `create-pool-mayhem.instruction.bin` | `90b2771dc753bc9d0aab3cd982a2d23f5006a58456722b42c50ca2ac8d057d4e` |
| `create-pool-mayhem.event.bin` | `832cb46a593e2564ed2769ddb55858dae1d178d157556f291372fe0981a4ec29` |
| `create-pool-cashback-mayhem.instruction.bin` | `a7567de73d69f00b3c5a87d017076f3e58e42c65024d684a5b2224b3158b3680` |
| `create-pool-cashback-mayhem.event.bin` | `16185b836b8fd675069603452ce12218a4ab64c400a4b02cfdb59c151244c143` |
| `create-pool-mayhem-current.instruction.bin` | `928d4fea56f05551a66e6227595587f440d13400f70da07d157c615da1333f94` |
| `create-pool-mayhem-current.event.bin` | `2b7403997360f026478d3bbc0b1019df6c3e64cb3c9dcc8e4f17d1f0f15cf636` |

## Historical bonding curves

Bonding curves use a separate Pump.fun program. The ordinary instruction
decoder retains its strict modern lengths. For historical **outer** creates,
`pumpfun::bonding_curve::historical::match_create` takes the instruction,
the raw CreateEvent log with its discriminator, and resolved account keys.
A result is a candidate and requires execution evidence from the caller.

| Variant | Bytes after three Borsh strings, instruction / log | Accounts | Curve bytes | Example slot |
| --- | --- | --- | --- | --- |
| Create before creator | 0 / 96 | 12 | 49 | 253858627 |
| Create before creator with event CPI | 0 / 96 | 14 | 49 | 267032258 |
| CreateV2 before cashback | 33 / 202 | 16 | 83 | 400286918 |
| CreateV2 before cashback with native SOL extension | 33 / 252 | 16 | 166 or 206 | 472338811 |

Require matching metadata, user, mint, curve and account roles. V2 also
requires the creator, Token-2022 and disabled mode flags. Verify user and
mint signatures, successful curve allocation and associated vault creation,
and that the same invocation emitted the log. For 14 or 16 accounts require
the identical event in a successful direct self-CPI. The 35-byte suffix at
slot 482934359 remains unsupported. A single slot is insufficient evidence
for a general decoding rule.
