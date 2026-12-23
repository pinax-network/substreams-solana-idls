# Pool and market initialization decoders

These APIs decode instruction bytes and their ordered accounts. They do not prove
transaction success, successful parent invocations, account ownership, or that a
pool is new. Consumers must establish those facts before persisting metadata.
Account helpers validate the required positions and 32-byte keys; they permit
remaining accounts when the program contract does. Instruction parsers reject
unknown discriminators and require complete known layouts. The documented
exceptions cover Pump `create_v2` EOF boundaries and the exact Launchpad
reservation for an absent transfer fee.

This page records the additive initializer coverage introduced after revision
`5c7a36d416a75cdd8d3affd51d292d2b88426776`. It is not a claim that every protocol
in the crate's swap catalog has a complete public initialization contract.
Existing swap APIs and previously serialized enum variant indices are preserved.

## Entry points

The usual `instructions::unpack` function returns the added typed variant.
`accounts::get_*_accounts` resolves the matching accounts from an `InstructionView`.
The protocol module names below are relative to `substreams_solana_idls`.

| Module | Instruction variants | Account helpers / required prefix |
| --- | --- | --- |
| `aldrin` | `Initialize` (AMM V2) | `get_initialize_accounts`, 14; underlying mints require reserve context |
| `byreal::clmm` | `CreatePool` | `get_create_pool_accounts`, 16 |
| `pancakeswap` | `CreatePool` | `get_create_pool_accounts`, 13 |
| `raydium::cpmm` | `instructions::unpack_initialize_v2` | `get_initialize_v2_accounts`, 19 |
| `raydium::launchpad` | `Initialize`, `InitializeV2`, `InitializeWithToken2022` | `get_initialize_accounts` / `get_initialize_v2_accounts`, 18; `get_initialize_with_token_2022_accounts`, 15 |
| `raydium::clmm::v3` | `CreateCustomizablePool`, `CreateCustomizablePoolV2`, `CreatePermissionedPool` | corresponding `get_create_*_accounts`, 13 / 14 / 15 |
| `phoenix` | `PhonenixInstruction::InitializeMarket` | `get_initialize_market_accounts`, 10; existing enum spelling retained |
| `darklake` | existing `InitializePool` | `get_initialize_pool_accounts`, 25 |
| `plasma` | existing `InitializePool` | `get_initialize_pool_accounts`, 10 |
| `moonshot` | existing `TokenMint` | `get_token_mint_accounts`, 11 |
| `boop` | existing `DeployBondingCurve`, `DeployBondingCurveFallback` | `get_deploy_bonding_curve_accounts` / `get_deploy_bonding_curve_fallback_accounts`, 10 |
| `dumpfun` | existing `Mint` | `get_mint_accounts`, 11 |
| `pumpfun::bonding_curve` | `CreateV2` | `get_create_v2_accounts`, 16; `get_create_v2_quote_accounts` for conditional token quote |
| `saros` | `Initialize` | `get_initialize_accounts`, 8 |
| `spl::token_swap` | additive `unpack_initialize` returns `InitializeInstruction` | `get_initialize_accounts`, 8 |
| `serum` | additive `unpack_initialize_market` returns `InitializeMarketInstruction` | existing `get_initialize_market_accounts` resolves the first 9; canonical execution also requires rent at index 9 |
| `stabble` | `Initialize` | `get_initialize_accounts`, 6; `get_initialize_mints` resolves ordered remaining asset mints |

The strict Serum entry point consumes the canonical version byte (0), little-endian
instruction tag (0) and exactly 34 payload bytes. The older generic unversioned
raw-payload decoder is unchanged. Likewise, the strict SPL Token Swap entry point
consumes tag 0 and exactly 97 payload bytes; the older generic unit `Initialize`
variant is unchanged. Use the new entry points when establishing initialization.

## Identity and metadata boundaries

- Aldrin AMM V2, SPL Token Swap and Saros initializers contain two reserve token accounts and an
  LP mint, but no underlying mint accounts. Resolve underlying mint identities
  from trustworthy token-account context; never use the LP mint as an asset mint.
- Stabble is the weighted swap program. Its fixed `mint` account is the LP mint,
  and its fixed `vault` is shared vault state. Underlying mint accounts are the
  ordered remaining accounts. Match their count to both `weights` and `max_caps`.
  Per-asset vaults, decimals and token program owners need separate account evidence.
- Pump `create_v2` has 16 fixed accounts. No remaining accounts means native SOL;
  otherwise at least three are required: quote mint, associated quote reserve,
  quote token program. Further quote-control and ancestor-curve accounts are
  checked by the executing program. The helper does not reimplement those checks.
- The official Pump contract accepts EOF before `creator_fee_bps` and before
  `is_holder_reward`. `unpack` accepts exactly 0, 8 or 9 suffix bytes after the
  fixed prefix, defaulting omitted fields to zero/false. Other partial fields and
  trailing bytes fail. Serialization emits the complete current struct.
- Boop deployment and Dumpfun mint create token/native-SOL bonding pools. Boop
  exposes a separate SOL vault. Dumpfun does not expose a separate native vault
  in its mint accounts; do not invent one. Native SOL is not an SPL mint.
- Boop's separate Meteora/Raydium migration instructions create destination
  program pools. Attribute their invoked initializers to those destination
  programs, not to a new Boop-owned pool.
- Pool decimals, deployment dates and historical availability are not inferred
  from source publication dates. A creation decoder cannot discover pools whose
  creation predates the indexed range.

## Source contracts

All references were inspected on 2026-10-26. Bundled IDLs below are existing
reference inputs at the pinned baseline revision, not newly inferred layouts.

| Coverage | Pinned reference |
| --- | --- |
| Aldrin AMM V2 | [official registry IDL](https://github.com/aldrin-labs/aldrin-registry/blob/b1db26ca326356e7bbdd582985a12f6c7a2bbdcf/src/idls/poolsV2.json), `initialize`; [official published SDK 0.4.51 constants](https://unpkg.com/@aldrin_exchange/sdk@0.4.51/dist/esm/constants.js), `POOLS_V2_PROGRAM_ADDRESS`; captured exact-program initialization described below |
| Byreal | [bundled CLMM IDL](https://github.com/pinax-network/substreams-idls/blob/5c7a36d416a75cdd8d3affd51d292d2b88426776/src/byreal/clmm/idl.json), `create_pool` |
| PancakeSwap | [bundled IDL](https://github.com/pinax-network/substreams-idls/blob/5c7a36d416a75cdd8d3affd51d292d2b88426776/src/pancakeswap/idl.json), `create_pool` |
| Raydium Launchpad | [bundled IDL](https://github.com/pinax-network/substreams-idls/blob/5c7a36d416a75cdd8d3affd51d292d2b88426776/src/raydium/launchpad/idl.json), three initialize variants |
| Raydium CLMM customizable | [official SDK](https://github.com/raydium-io/raydium-sdk-V2/blob/73e95fcb3cf5df55637286a573655e5f64182b62/src/raydium/clmm/instrument.ts), V1/V2 layouts and discriminators; [program fee enum](https://github.com/raydium-io/raydium-clmm/blob/edfc5c0a0cd8084ed694668391174a35b5246cf5/programs/amm/src/states/pool_fee.rs) |
| Raydium CLMM permissioned | [program source](https://github.com/raydium-io/raydium-clmm/blob/edfc5c0a0cd8084ed694668391174a35b5246cf5/programs/amm/src/instructions/create_permissioned_pool.rs); [October 22 rename/removal notes](https://github.com/raydium-io/raydium-docs-v1/blob/36823847c22064f9ba0aa4d931f2a181fbbcd5a5/products/clmm/instructions.mdx) |
| Phoenix | [bundled Shank IDL](https://github.com/pinax-network/substreams-idls/blob/5c7a36d416a75cdd8d3affd51d292d2b88426776/src/phoenix/idl.json), tag 100 |
| Moonshot | [bundled IDL](https://github.com/pinax-network/substreams-idls/blob/5c7a36d416a75cdd8d3affd51d292d2b88426776/src/moonshot/idl.json), `tokenMint` |
| Darklake | [official SDK account metas](https://github.com/darklakefi/sdk-on-chain/blob/dab51a2a5180127228ce760432f61001fb26d3f7/src/account_metas.rs), `DarklakeAmmInitializePool`; matching construction in the SDK's AMM implementation |
| Plasma | [official IDL](https://github.com/Ellipsis-Labs/plasma/blob/86fb3503e3a02c1dea2e8b6c2ed156d61a0b4a1b/idl/plasma.json), `InitializePool` tag 6 |
| Pump bonding | [official IDL](https://github.com/pump-fun/pump-public-docs/blob/8cda1fa30ea658b20909d8aedf002047119388d2/idl/pump.json), `create_v2`, including remaining-account and EOF documentation |
| SPL Token Swap | [official instruction source](https://github.com/solana-labs/solana-program-library/blob/264ca72de06b0c2b45c0b15d298000fe3f82db2e/token-swap/program/src/instruction.rs) |
| Saros | [official SDK instruction builder](https://github.com/saros-xyz/saros-sdk/blob/60a36e36f72a7a29f68dbd83c31b2565482b345c/src/swap/sarosSwapIntructions.js) |
| Serum | [official instruction source](https://github.com/project-serum/serum-dex/blob/92992b308885f5323b3f51eb1a0c899e35c62cb3/dex/src/instruction.rs) |
| Stabble | [official initializer](https://github.com/stabbleorg/amm_v1/blob/ecae315d90d9b056545d1ec86679e6cb40090217/programs/weighted-swap/src/instructions/initialize.rs); [official SDK remaining accounts](https://github.com/stabbleorg/amm-sdk/blob/b3ce8a43aa4601b5bfa6c8daeba9e108ab364d2b/packages/sdk/src/programs/weighted-swap.ts) |

Boop and Dumpfun account contracts come from the public on-chain Anchor IDL
responses for the exact program constants in `src/boop/mod.rs` and
`src/dumpfun/mod.rs`. Relevant instruction extracts, retrieval URLs, response
program IDs, retrieval date and complete-response SHA-256 hashes are retained in
[`tests/fixtures/pool-initialization`](../tests/fixtures/pool-initialization/).
The service reports `type: anchor` and `valid: true`. Independently, the canonical
Anchor IDL address was derived from each program ID (empty-seed program PDA,
then `create_with_seed` using `anchor:idl`). Public finalized `getAccountInfo`
responses confirm that each IDL account is owned by that exact program. Their
zlib-decoded instruction definitions equal the extracts byte-for-byte as JSON
values. The compressed RPC responses are retained beside the extracts, which
record IDL account addresses, owners, slots, and response/data/IDL hashes.
This is program-published IDL provenance, not a successful creation fixture.
See the [service documentation](https://idl.solana.com/docs).

## Historical pool creation

### Raydium CLMM

Use [`raydium::clmm::v3::historical::create_pool`](../src/raydium/clmm/v3/historical.rs)
with exactly 11 resolved accounts. The [earlier constructor](https://github.com/raydium-io/raydium-clmm/blob/b8f7ed9ea43fd2d8912d09e10b627b5d813fb1ae/programs/amm/src/instructions/create_pool.rs)
takes just a square root price after the discriminator. The [later constructor](https://github.com/raydium-io/raydium-clmm/blob/e0e749bef055756fb44d8803ed34068d4fe042fd/programs/amm/src/instructions/create_pool.rs)
adds an opening time. Only zero is qualified for the latter. The reader checks
mint order, pool and vault addresses, price bounds and the SPL program tail.
A 24-byte prefix could be a truncated modern instruction. Check the full layout
and call `matches_event` on the unique `PoolCreatedEvent` emitted directly by
the same successful invocation. Verify the signed observation allocation,
new pool account and both token vaults. See the [captures](../tests/raydium_clmm_historical.rs).

### Meteora DLMM

[`meteora::dlmm::historical::decode`](../src/meteora/dlmm/historical.rs)
takes the original outer initializer and its direct `LbPairCreate` event
instruction in the same transaction. It binds the event authority, pair,
ordered X and Y mints, bin step and [derived addresses](https://github.com/MeteoraAg/dlmm-sdk/blob/3a8ffd8b3c0b0f6af44dd026b7969a765d819e45/ts-client/src/dlmm/helpers/derive.ts).
Keep the original mint order when returning assets. Sorting is only for
the pair address. The permissioned layouts follow the [preset](https://www.npmjs.com/package/@meteora-ag/dlmm/v/1.0.6)
and [explicit bounds](https://www.npmjs.com/package/@meteora-ag/dlmm/v/1.2.2)
forms. Both require proof of the base signer.

The 13-account pre-preset initializer and the three customizable forms are
based on [finalized transaction captures](../tests/fixtures/pool-initialization/meteora-dlmm-historical.txt).
The latter carry one or two undocumented zero bytes after complete parameters.
Only the observed flag and suffix combinations are supported in the event-bound
reader. Generic instruction decoding remains strict. Verify the committed
invocation trace, funder, new pair, oracle and reserve allocations, SPL or
Token-2022 account initialization and opening balances in the consumer.
[Negative tests](../tests/meteora_dlmm_historical.rs) cover event provenance,
corruption and unsupported suffixes.

### Meteora Dynamic AMM v1

Use [`meteora::amm::initialization::decode`](../src/meteora/amm/initialization.rs)
for the ordered mint pair, pool, token program and optional custody accounts.
It checks the argument layout and program accounts together. Two permissioned
variants have the same account count but different vault roles. A creation
without a deposit leaves both custody accounts absent. Never substitute a vault
state or LP receipt account for a token account.

The six named public initialization selectors use the Anchor snake_case names.
The instruction reader still accepts the older camelCase selectors. The early
`Initialize` and permissioned deposit forms have their own checks in the
identity reader. The [layout tests](../tests/meteora/pool_initialization.rs)
cover historical curve arguments and pre-metadata accounts.

### Raydium Launchpad

[`InitializeWithToken2022`](../src/raydium/launchpad/instructions.rs) normally
ends with a Borsh option for transfer fees. Some clients reserve ten bytes
for the two fee fields even when the option is absent. Only a decoded
`None` followed by exactly ten zero bytes is accepted as this alternative.
A present fee must consume the payload. The [CPI event reader](../src/raydium/launchpad/anchor_cpi_event.rs)
accepts the bundled IDL marker for `PoolCreateEvent` as well as the previous
marker. An event by itself cannot prove that an initializer committed.

### Raydium CPMM InitializeV2

The [program](https://github.com/raydium-io/raydium-cp-swap/blob/4de13496fb3d80a69265cc9765f497f13a877908/programs/cp-swap/src/lib.rs)
takes three little-endian u64s and an optional creator fee side. The
[account layout](https://github.com/raydium-io/raydium-cp-swap/blob/4de13496fb3d80a69265cc9765f497f13a877908/programs/cp-swap/src/instructions/initialize_v2.rs)
drops the rent sysvar from Initialize. Use the separate V2 reader to
preserve exhaustive matches on the existing instruction enum. The named
account prefix permits remaining accounts. `is_canonical()` checks mainnet
programs, fee receiver, mint order and six PDA derivations. Independently
signed pool addresses require a different proof.

[Slot 481480850, transaction 215](https://solscan.io/tx/Ckt4Cs255ypLMAiL7zgEf78RGXTehQyHSohw79ZtkccT4SUb4ZWL7P7nkQr9fZizoxWogWpwPCxaCjbJNKQUb89)
supplied the [fixture](../tests/raydium_cpmm_initialize_v2.rs). Outer
instruction 5 used 19 accounts and `Some(OnlyToken0)`. Verify the creator
signature, committed invocation, allocations and deposits separately before
admitting a pool.

### Raydium AMM v4

[`raydium::amm::v4::historical`](../src/raydium/amm/v4/historical.rs)
separates an early signed 108-byte instruction and two-byte forms from
the canonical `Initialize` and `Initialize2` readers. The two-byte form
could also be a truncated instruction. A successful parse only supplies
the proposed accounts and layout. When the layout uses a separate order
setup, call `Initialize::setup` on the following instruction to bind the
pool, vaults, orders and market.

Consumers must verify the actual AMM program, era, signer or allocation,
committed invocation tree, Serum operations, SPL minting and both vault
balances before admitting a creation. Keep the coin and PC mints in
instruction order, independent of trade direction.

## Aldrin AMM V2 source binding and captured evidence

The official registry's `poolsV2.json` supplies `initialize(signerNonce: u8,
curveType: u8)` and the 14-account layout. The official published
`@aldrin_exchange/sdk@0.4.51` assigns `POOLS_V2_PROGRAM_ADDRESS` to the crate's
exact `CURVGoZn8zycx6FXwwevgBTB2gVvdbGTEpvMJDbgs2t4` program. Its
`dist/esm/pools/pool.js` binds the V2 swap constructor to that constant, and its
`dist/esm/pools/layout.js` declares the complete V2 pool state matching the
registry IDL. This SDK builds instructions directly rather than importing the IDL.
The package tarball integrity was verified against NPM's published SHA-512 value;
the version, integrity, URL and binding files are recorded in the fixture manifest.

Public finalized transaction `4C1z3zxydcyVKGJFN8ahpwBGMfjmQGYHrMMoFzi768ue1eVYeGDbomcSSYVV4RdRWmKyb5bTyqZ4CK9ymjBxA1GJ`
is recorded in [`aldrin-initialize.json`](../tests/fixtures/pool-initialization/aldrin-initialize.json).
At slot 193097357 its successful instruction invokes that exact program with
`afaf6d1f0d989bedfe00`, all 14 accounts, and untruncated logs. It creates pool
`931bAjQx4RtbBjreP8HTNEu7ykozk4QXyYj3hiaJNdH`. The full RPC response, instruction
bytes and resolved account bytes are retained beside the manifest. The parser
fixture checks that nonce 254, curve type 0 and the account mapping match this
captured instruction. Full transaction success/provenance projection remains the
consumer's responsibility.

The canonical Anchor IDL account was absent for this program when checked; this
qualification uses official published source corroborated by captured successful
execution, not an on-chain IDL claim. The pre-existing CLOB-shaped
`InitializeMarket` API is retained for compatibility and is not used to identify
AMM V2 pool creation. The program address in the README now matches the module.

## Explicit public-contract gaps

This change does not invent initializers for swap-only catalog entries. The
Lifinity V2 on-chain IDL returned for its exact program ID does not include a pool
initializer. Public Obric integrations expose swaps but have not established
creation account contracts for the catalog's V2/V3 program IDs. SolFi V1/V2 and
GoonFi likewise have no established public creation layout in this change.
Heaven explicitly describes integration as private in its
[published integration repository](https://github.com/heavenxyz/heaven-integration/blob/b963f63cab94ba6e28c98b5fb3975e9edd4af9cd/README.md).
Missing IDL retrieval alone is not proof that a program is private or has no
initialization instruction. These gaps require an authoritative contract or
independently validated creation evidence before admission.

## Validation

`tests/pool_initialization.rs` constructs independent wire fixtures and distinct
account keys. It checks exact scalar/string/vector/option fields, every required
account position, missing and malformed keys, conditional quote accounts,
truncation, trailing bytes, and documented Pump EOF compatibility. Existing
Moonshot, Darklake, Plasma, Boop and Dumpfun instruction parsers are checked with
the newly added account layouts. `tests/raydium_pool_creation.rs` covers the three
additional CLMM families, their distinct account layouts and invalid wire fields.
The Aldrin fixture is a captured successful instruction; the other added families
use synthetic parser fixtures. Existing
Pump AMM captured tests and their separate coverage remain documented in
[`pump-amm-creation.md`](pump-amm-creation.md).
