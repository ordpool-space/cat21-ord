# CLAUDE.md

Fork of the [ord client](https://github.com/ordinals/ord) that indexes CAT-21 via the **fake inscription** approach, on branch `index-cat21`. Family-wide rules live in the workspace `CLAUDE.md`; this file is fork-specific.

ord is taught to treat `nLockTime=21` transactions as inscriptions. They are not real ones (no `OP_FALSE OP_IF` envelope exists on chain), but ord does not need to know: once they count as inscriptions, sat tracking, transfers and the whole API work unchanged. Approach borrowed from `labitbu/pathologies`.

## RULE: The CAT-21 mapping is binding

- [`docs/cat21-mapping.md`](../docs/cat21-mapping.md) maps the CAT-21 protocol to the code in this repo that indexes and serves it, with the spec, ord and parser versions it was read against.
- These mappings are binding. Code follows them. Deviations and changes only with the maintainer's explicit yes. Read the mapping before any change in this area.
- `static/cat21.js` is pinned by content in `FORK.md`; a changed hash without a named parser sha is a defect.

## RULE: A cat is never cursed

- CAT-21 has no cursed cats: every cat gets the next positive number, in mint order, without gaps. A bonus cat minted onto a sat that already carries a cat is a normal cat like any other.
- Curse, vindication and the jubilee height are ord concepts for real inscriptions. They play no part in CAT-21; with `--index-cat21`, nothing curse-related needs to be considered or kept working for cats.
- Pinned by `tests/cat21.rs` `bonus_cat_on_an_already_catted_sat_gets_the_next_positive_number` (a bonus cat on regtest, far below the jubilee height, is number 1).

## RULE: Lint before every commit

```bash
cargo fmt -- --check
RUSTFLAGS="--deny warnings" cargo clippy --all --all-targets
cargo test
cargo build --release
```

Why: CI runs both checks with `--deny warnings` and fails on any warning or formatting issue.

## RULE: Keep useful comments

- Trim the text inside a comment (no bombast, no LLM-speak, no before/after history); keep the block.
- Specifically keep the CAT-21 indexing rationale and the "this differs from upstream ord because..." notes around `// CAT-21 😺 - START` blocks.

Why: the next upstream merge needs to know why a line diverges, and that cannot be reconstructed from the code.
Ref: workspace `CLAUDE.md` "Keep JSDoc and 'why' comments in every cleanup pass".

## RULE: Every CAT-21 change is marked and minimal

- Wrap all CAT-21 code in `// CAT-21 😺 - START` and `// CAT-21 😺 - END`.
- Add new code alongside existing code. Do not change existing lines where it can be avoided.
- Touch only what is necessary.

Why: every changed line is a potential conflict when upstream changes are brought in.

## RULE: Keep templates upstream-clean, put display changes in the middleware

- Never add `%% if index_cat21` conditionals to templates for display-only changes; they belong in `cat21_text_layer`.
- Exceptions, all needing data only the template can reach: `inscription.html`'s traits section (`txid`, `block_hash`, `fee`, `weight`), its Genesis Cat text and `price 21 BTC` row (`self.number == 0`), and the cat-only `preview-cat21.html` template.

## RULE: Fork management

- `index-cat21` is the default branch and takes the place of `main` in the family rules for this repo: commit and push straight to it.
- **PR #1 stays open permanently.** It documents the full delta against upstream. Never merge it.
- `index-cat21` carries our commits on top of upstream. A new ord release comes in as a merge of `ordinals/ord` master (`bcb3b81e`, 0.29.2). A single upstream fix needed before the next merge may come in by cherry-pick (`2d21a837` from ordinals/ord#4553).

## RULE: Run the server from systemd, never by hand

- The production unit lives in the private deployment configuration, not in this repo: `--index-sats --index-addresses --index-cat21`, `server --disable-html` on a loopback address behind a tunnel, auto-restart, journald. `deploy/` here holds upstream's stock units and is not what runs.
- Never start either with `nohup`.

## RULE: Update the docs that describe the fork when the fork changes

- Review `FORK.md`, `.claude/CLAUDE.md`, `README.md` and the [wiki](https://github.com/ordpool-space/cat21-ord/wiki) for anything the change made stale.
- Wiki clone: `git@github-ord-dev:ordpool-space/cat21-ord.wiki.git`.

## Flags

| flag | status |
|---|---|
| `--index-cat21` | REQUIRED, enables CAT-21 indexing mode |
| `--index-sats` | REQUIRED, sat tracking for ordinal theory |
| `--index-addresses` | recommended, address lookups |
| `--index-inscription-history` | optional, records every cat mint and move (`FORK.md`, Changes Pending Upstream); on a new index, or added to an existing one with `ord index backfill-history` |
| `--no-index-inscriptions` | INCOMPATIBLE: cats ARE inscriptions here |
| `server --max-concurrent-requests <N>` | optional. Default with `--index-cat21`: twice the CPU cores |
| `server --max-queued-requests <N>` | optional. Default with `--index-cat21`: the value of `--max-concurrent-requests`; requests beyond running plus waiting get 503 with `Retry-After` |
| `server --request-timeout <DURATION>` | optional. Default with `--index-cat21`: 10s; a request not answered in time gets 504 |
| `server --batch-limit <N>` | optional. Default with `--index-cat21`: 1000 (POST `/outputs`, `/inscriptions`, `/missing`) |
| `server --address-output-limit <N>` | optional. Default with `--index-cat21`: 10000; `/address` and `/outputs/<address>` answer 400 for an address with more outputs |
| `server --disable-html` | production: answers only `Accept: application/json`, plus `/cat21/alive` and a Disallow-all `/robots.txt`; everything else gets 406 before any index read (`cat21_html_gate`). A JSON request still reaches routes that render HTML whatever the Accept unless they are refused by name (`/`, `/clock`, `/parents/`): `/gallery/<id>`, `/collections` and `/satscard` answer HTML to it (recorded deviation CAT-11 in `docs/cat21-mapping.md`) |

Without `--index-cat21` ord behaves 100% like upstream. With it, the indexer ignores all real inscriptions (it does not even parse tapscript witnesses), checks `nLockTime == 21` on every transaction, creates a fake empty envelope for matches, and uses `first_cat21_height` (block 815855, a start height below the genesis cat at block 824205) instead of `first_inscription_height`.

## Key files

| file | CAT-21 change |
|---|---|
| `src/options.rs` | `--index-cat21` CLI flag |
| `src/settings.rs` | wires the flag through; overrides `first_inscription_height()` when active |
| `src/chain.rs` | `first_cat21_height()`, block 815855 (scan start; the genesis cat is in block 824205) |
| `src/index/updater/inscription_updater.rs` | the nLockTime check and fake envelope creation |
| `src/subcommand/server.rs` | `cat21_url_rewrite` (inbound `/cat/`, `/cats`, `/history/cat/`), `cat21_text_layer`, the `--disable-html` gate, the `/cat21/alive` route, the address output cap and the null/unbound outpoint refusal |
| `src/subcommand/server/load_limit.rs` | concurrency limit and request timeout, the outermost layer (see `FORK.md`, Load limits) |
| `src/wallet.rs` | `cat21_decat_json`, the inverse rename for ord's own wallet |

## Display layer

<!-- long-rule: two middlewares with ordering constraints and a corruption guard -->

Two axum middlewares in `server.rs` hold every cat21 display transformation.

**`cat21_url_rewrite` (inbound)** rewrites `/cat/` to `/inscription/`, `/cats` to `/inscriptions` and `/history/cat/` to `/history/inscription/` BEFORE route matching. It wraps the main router from outside via `Router::new().fallback_service(inner).layer(...)`, because `Router::layer()` runs after route matching and would be too late.

**`cat21_text_layer` (outbound)** transforms HTML, CSS and JSON bodies when `--index-cat21` is active:

- Terminology: `Inscription` to `Cat`, `inscription` to `cat`, across HTML text, CSS selectors (`.inscription` to `.cat`) and JSON field names (`"inscriptions"` to `"cats"`).
- **Sat-name protection**: `protect_field` prevents data corruption for sat names containing "inscription" (names are base-26 numbers). Before the blanket replace it scans `"name":"..."` JSON, `<dt>name</dt><dd>...</dd>` HTML and `/sat/...` URLs, swaps in a placeholder, and restores afterwards. Handles multiple occurrences.
- Home title `<title>Ordinals</title>` to `<title>CAT-21</title>`; nav `<sup>beta</sup>` to `<sup>CAT-21</sup>` plus the genesis cat logo link.
- Injects `cat21-page.css` and the `public-pixel.woff2` preload after `modern-normalize.css`.
- Strips `<h2>0 Runes</h2>` (always 0 in cat21 mode). Transaction page gains a line break after "Transaction", the txid, and an ordpool.space link.
- `Content-Length` is recalculated after replacement.

**Layer ordering**: list the outbound `cat21_text_layer` BEFORE the `Extension` layers (innermost in the onion) so it can extract `ServerConfig`, but AFTER `CompressionLayer` so it sees uncompressed bodies.

## Wallet in cat mode (`ord --index-cat21 wallet ...`)

`cat21_text_layer` rewrites JSON too, which breaks ord's own wallet: it is a serde consumer of the canonical ord schema, so a renamed `/status` (`blessed_inscriptions` to `blessed_cats`) fails to deserialise, and every wallet command fetches `/status` in `WalletConstructor::build`.

The fix is symmetric with the server. `WalletConstructor`/`Wallet` read `settings.index_cat21()` and run every response body through `cat21_decat_json` (`src/wallet.rs`, the inverse rename) before parsing, so the canonical `api::*` structs deserialise unchanged. Without the flag the wallet is vanilla ord and decat is a no-op.

Caveat: the reverse pass is a blanket substring replace. The forward pass is safe on bech32 because "inscription" contains no `i`/`o`; the reverse is not, because "cat" is valid bech32, so a rare address containing the literal "cat" would be rewritten. The field names the wallet relies on reverse cleanly. See the `cat21_decat_json` doc comment.

## What comes free, and what needs no routes

Once cats appear as inscriptions, ord handles sat assignment (first sat of the first output), transfer tracking, API endpoints (`/inscription/<txid>i0` and `/cat/<txid>i0`), address lookups and database storage.

`/cat/{id}` and `/cats` need no routes: the inbound rewrite maps them onto the existing `/inscription/` and `/inscriptions` routes. The one added route is `/cat21/alive`, the liveness endpoint.

## Documentation

`FORK.md` describes what the fork changes and how. The [wiki](https://github.com/ordpool-space/cat21-ord/wiki) holds the human setup guides (Developer HowTo, Bitcoin guides, Ord guide). Full setup for the commands above is in the wiki.
