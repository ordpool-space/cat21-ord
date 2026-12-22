# CAT-21 indexing mapping

This mapping is binding (see `.claude/CLAUDE.md`, "RULE: the CAT-21 mapping is binding"). It holds only rows whose code lives in this repo: how cat21-ord turns the CAT-21 protocol into ord's inscription index and serves it. Parser, indexer, SDK and wallet rows live in their own repos.

## Sources

| Source | Version |
|---|---|
| CAT-21 protocol spec | `ordpool-space/cat21` `README.md` at `f17b5af` |
| ord (upstream) | `ordinals/ord` master at `54cb52c8` (0.29.2 plus ordinals/ord#4591, #4595, #4596 and #4597), merged into `index-cat21` (`git merge-base index-cat21 upstream/master`, `git describe` `0.29.2-7-g54cb52c8`) |
| CAT-21 renderer | `ordpool-space/ordpool-parser` `src/cat21/**`, compared at `24b9177cf9aeac915a1bc038160141995d81d05d` |
| This repo | `index-cat21` at `d0eb70a397e91336afe0c30bde024809b372fb6e` (line numbers below) |

## Table

Variants: `mainnet` and `test-chains` (regtest, signet, testnet, testnet4) where the code branches on the chain; `json` and `html` where it branches on the response type; `all` where it does not branch.

| ID | Source prescribes | Our code | Variants | Conformance | Deviation | Test |
|---|---|---|---|---|---|---|
| CAT-01 | "A CAT-21 mint transaction has its `nLockTime` set to `21`. No exceptions." (README.md:37) | `src/index/updater/inscription_updater.rs:93-94`, `if tx.lock_time.to_consensus_u32() == 21 { vec![ParsedEnvelope::default()] }` | all | match | | `tests/cat21.rs` `cat21_transaction_is_indexed_as_inscription`, `non_cat21_transaction_is_not_indexed` |
| CAT-02 | No exceptions, coinbase included (README.md:37) | The coinbase is processed last with empty input entries (`src/index/updater.rs:544-554`); its null prevout is skipped (`inscription_updater.rs:107-110`) before the envelope loop (`:153`), so a coinbase with `nLockTime` 21 never becomes a cat | all | deliberate | A coinbase is never a cat here; the parser flags one (ABWEICHUNGEN B-18, handled in the spec and parser docs) | none |
| CAT-03 | "Every CAT-21 mint transaction reveals exactly one cat." (README.md:41) | one default envelope per transaction (`inscription_updater.rs:94`), id `<txid>i0` (`:158-161`) | all | match | | `tests/cat21.rs` `multiple_cat21_transactions_get_sequential_numbers`, `two_cat21_transactions_in_same_block` |
| CAT-04 | The cat sits on the first sat of the first output (README.md:45) | envelope at input 0, offset 0; flotsam goes to the first output whose range covers offset 0 (`inscription_updater.rs:296-322`) | all | match | A 0-value first output moves the cat to the next output, a 0-value input 0 leaves it unbound (latent, ABWEICHUNGEN D-12) | none |
| CAT-05 | "Earlier cats receive lower numbers" and "lower numbers can never be assigned again" (README.md:59): every cat gets the next positive number | ord's blessed counter (`inscription_updater.rs`, `Origin::New`); with `--index-cat21` a cat is never cursed and never vindicated (`cursed` and `vindicated` carry `!index.settings.index_cat21()`), so a cat on an already catted sat before the jubilee is numbered like any other | all chains | match | | `tests/cat21.rs` `bonus_cat_on_an_already_catted_sat_gets_the_next_positive_number`, `multiple_cat21_transactions_get_sequential_numbers` |
| CAT-06 | "A single CAT-21 ordinal can carry multiple cats." (README.md:16, :57) | ord's `reinscription` charm, renamed `recat` in every outbound body by `cat21_text_layer` (`src/subcommand/server.rs`) through `cat21_transform_text` (the `.replace("inscription", "cat")`); ord's own wallet reverses it (`src/wallet.rs`, `CAT21_JSON_RENAMES`) | json, html | match | | `server.rs` `transform_text_json_charms_untouched`, `wallet.rs` `decat_reverses_reinscription_charm_value`, `tests/cat21.rs` `bonus_cat_on_an_already_catted_sat_gets_the_next_positive_number` (a second cat on one sat, indexed and numbered) |
| CAT-07 | Cat #0 is the first `nLockTime` 21 transaction, at block 824205 (README.md:76) | scan start `first_cat21_height` (`src/chain.rs:64-72`, mainnet 815855, test chains 0), used by `first_inscription_height` when `--index-cat21` is set (`src/settings.rs:553-563`) | mainnet, test-chains | match | Blocks below 815855 are not scanned | none (integration tests run at height 0) |
| CAT-08 | Real inscriptions are not cats | with `--index-cat21` the envelope parser is bypassed (`inscription_updater.rs:89-100`) and cats are never hidden (`:220`) | all | match | | `tests/cat21.rs` `without_index_cat21_flag_nlocktime21_is_not_indexed`, `index_cat21_and_no_index_inscriptions_are_mutually_exclusive` |
| CAT-09 | The fee rate trait is `fee / (weight / 4)` (parser `cat21-parser.service.ts:35-36`) | ord stores `weight` and `size` per cat (`inscription_updater.rs:227-228`); `static/preview-cat21.js:10-11` and `static/cat21-traits.js:10-11` compute `fee / (weight / 4)`, 0 when the weight is 0 | html | match | | `tests/cat21.rs` `cat21_preview_has_correct_fee_and_weight` |
| CAT-10 | "The artwork is defined by the reference implementation in the ordpool-parser repository" (README.md:90) | `static/cat21.js`, a vendored ordpool-parser bundle: git blob `fedcb60ba0759a6bdb594f16125301cebe2308f2`, SHA-256 `ccff618b24541ca172cbf31e4e3c77333e85a190f6e3559f0d8c60acb6db97dc`, last changed in `2d170686`. The parser revision it was built from was not recorded. Its `MooncatParser.parseAndGenerateSvg` and `createCatHash` give output identical to ordpool-parser `24b9177` for cats #0 to #1063, a fee-rate sweep and the placeholder (0 SVG and 0 trait differences, 2026-12-08) | html | match | | none in this repo |
| CAT-11 | `--disable-html` refuses everything but JSON consumers (`.claude/CLAUDE.md`, Flags) | `cat21_html_gate` (`src/subcommand/server.rs:751-785`) lets every request with `Accept: application/json` through and refuses `/`, `/clock` and `/parents/` explicitly | json, html | deliberate | Routes that render HTML whatever the Accept and are not in the explicit list answer HTML to a JSON request: `/collections` and `/satscard` gave 200 `text/html` on ord.cat21.space (ABWEICHUNGEN D-16); `/gallery/<id>` answers JSON to `Accept: application/json` since ordinals/ord 0.29 | `tests/json_api.rs` `disable_html_gate_refuses_non_json` covers the refused routes; no test pins the two that pass |

## Variant branches

- Chain: CAT-07 (scan start) branches per chain in `src/chain.rs`. The jubilee height does not reach cats (CAT-05). Integration tests run with `integration_test` set, so `first_inscription_height` is 0 there (`src/settings.rs:554-555`).
- Response type: `cat21_transform_text(text, is_html_or_css)` renames terms in both, and swaps charm emojis only for HTML and CSS.
- Flag: without `--index-cat21` every row above is inert and cat21-ord indexes and serves as ord 0.29.2 does.

## Recorded deviations

CAT-02, CAT-11. Both need the maintainer's explicit yes to change. Neither has a test pinning today's behaviour yet: this repo has no code table or contract test for this mapping.
