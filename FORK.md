
# CAT-21 Development Summary

## The Fake Inscription Approach

CAT-21 cats are not real inscriptions — there's no `OP_FALSE OP_IF` envelope in the transaction. But ord doesn't need to know that. By creating a fake inscription envelope for every `nLockTime=21` transaction, ord's entire inscription pipeline kicks in automatically: sat tracking, transfer detection, API endpoints, address lookups.

## How It Works — The `--index-cat21` Flag

Without the flag, ord behaves 100% like upstream. All existing tests pass. With `--index-cat21`, the indexer switches to CAT-21 mode: real inscriptions are completely ignored (not even parsed), and only `nLockTime=21` transactions are indexed.

**Important**: `--index-cat21` and `--no-index-inscriptions` are mutually exclusive. Cats are indexed as inscriptions, so disabling inscriptions would disable cats too. The binary will error if both are set.

### 1. CLI flag — `src/options.rs` + `src/settings.rs`

The `--index-cat21` flag (or `ORD_INDEX_CAT21` env var) activates CAT-21 indexing. When active, `first_inscription_height()` returns `first_cat21_height` (block 815855) instead of the normal inscription start height.

### 2. Core logic — `src/index/updater/inscription_updater.rs`

When `--index-cat21` is active, `from_transaction()` is bypassed entirely. Instead, the updater checks `nLockTime == 21` directly and creates a fake empty envelope. Real inscriptions are completely ignored — not even parsed.

A cat is never cursed or vindicated: with `--index-cat21` the `cursed` and `vindicated` origins are always false, so every cat takes the next positive number, including a bonus cat minted onto a sat that already carries a cat. ord's curse rules and the jubilee height apply to real inscriptions only.

### 3. Start height — `src/chain.rs`

`first_cat21_height()` defines block 815855 as the mainnet scan start, so ord skips earlier blocks. It lies below the genesis cat (cat #0, block 824205), which is therefore inside the scanned range.

### 4. Database format — `src/index/entry.rs`

`InscriptionEntryValue` adds a `weight: u64` field (10th tuple element) for storing the transaction's weight. This changes the on-disk redb format. A cat21-ord index is **not compatible** with upstream ord and vice versa. Always build a fresh index when switching between them.

## What Ord Gives Us For Free

- **Sat assignment**: first sat of first output (exactly what CAT-21 needs)
- **Transfer tracking**: every time the sat moves, ord tracks it
- **API**: `/inscription/<txid>i0` gives current owner, sat number, transfer history
- **Address lookups**: which cats does this address own?
- **No custom database tables**: ord's existing redb handles everything

## Cat Numbers = Inscription Numbers

Because `--index-cat21` ignores all real inscriptions, the only things in the index are cats. This means ord's inscription number IS the cat number. The genesis cat (block 824205) gets inscription number 0 = **cat #0**. The next cat gets inscription number 1 = **cat #1**, and so on. This matches the official "cat number" as shown on the [Dune dashboard](https://dune.com/ethspresso/cat21).

No translation between inscription numbers and cat numbers is needed — they are the same thing in this dedicated index.

## Server: Display Layer + Routes — `src/subcommand/server.rs`

### Two-Middleware Architecture

All CAT-21 display transformations use two axum middlewares. Templates render plain upstream content; the middlewares handle all renaming and URL mapping:

**`cat21_url_rewrite` (inbound)** — Rewrites `/cat/` → `/inscription/` and `/cats` → `/inscriptions` URLs before route matching. Applied via an outer `Router` wrapping the main one with `fallback_service`, because `Router::layer()` runs AFTER route matching and can't rewrite URLs in time. No separate route handlers needed — zero diff with upstream routes.

**`cat21_text_layer` (outbound)** — Transforms response bodies:

- **Terminology**: `Inscription` → `Cat` / `inscription` → `cat` (HTML, CSS, and JSON)
- **Sat name protection**: Sat names are base-26 encoded numbers (e.g., the sat literally named "inscription"). The `protect_field` helper temporarily replaces "inscription" with a placeholder inside name fields and `/sat/` URLs before the blanket replacement, then restores it afterward. This prevents data corruption.
- **Home page title** → `CAT-21`
- **Nav superscript** → `CAT-21` + genesis cat logo link
- **Injects** `cat21-page.css` + `public-pixel.woff2` font
- **Strips** `0 Runes` heading
- **Transaction page**: Adds line break after "Transaction", shows txid, adds ordpool.space link
- **Content-Length**: Recalculated after body replacement to match the new body size

### JSON API

The terminology replacement also applies to JSON responses (`application/json`). Field names are renamed: `"inscriptions"` → `"cats"`, `"inscription_count"` → `"cat_count"`, etc. Clients consuming the JSON API should use the cat terminology, not standard ord field names.

### CORS

With `--index-cat21` the explorer and JSON routes (and the fallback) answer `Access-Control-Allow-Origin` only for `https://ordpool.space`, `https://cat21.space`, `https://cubes.haushoppe.art`, and `http://localhost` / `http://127.0.0.1` on any port (`cat21_cors_origin_allowed`), with `Vary: Origin`. Any other origin, `null` included, gets no header. The recursive routes (`/r/*`, `/blockhash`, `/blockheight`, `/blocktime`, `/cat21/alive`) and the proxiable content routes (`/content`, `/r/inscription`, ...) keep `*`: inscriptions run in sandboxed iframes whose requests carry `Origin: null`, and allowing `null` is the same as allowing everyone. Without the flag every route answers `*`, as upstream does.

### Load limits

With `--index-cat21` the server bounds its own load (`src/subcommand/server/load_limit.rs`, `src/subcommand/server.rs`). Without the flag nothing changes, except that `--max-concurrent-requests`, `--max-queued-requests`, `--request-timeout` or `--address-output-limit`, when given, take effect.

- **Concurrency limit**: at most `--max-concurrent-requests` requests run at a time (default twice the CPU cores the process may use), at most `--max-queued-requests` wait for a slot (default: as many as may run), and every request beyond that gets `503` with `Retry-After` at once. ord reads its index synchronously inside `block_in_place`, so every running request holds a thread; the second slot per core keeps the cores busy while reads wait on disk. The waiting room lets cat21-indexer's sync, which fetches 50 cats in parallel and stops at the first failed lookup, through as a whole batch.
- **Timeout**: a request not answered within `--request-timeout` (default 10 s, waiting time included) gets `504`. cat21-indexer aborts its ord requests after 30 s, so it reads a status instead of an aborted connection. The handler runs in its own task, because tower's `Timeout` cannot preempt a handler inside `block_in_place`. Work that is already running finishes in the background and keeps its slot, so a 504 does not open room for more concurrent work.
- The 503 and the 504 carry `Access-Control-Allow-Origin: *`, so a browser page can read the status.
- **Batch limit default**: `--batch-limit` (POST `/outputs`, `/inscriptions`, `/missing`) defaults to 1000, the value the production server runs with.
- **Addresses**: `/address/<address>` and `/outputs/<address>` answer `400` when the address has more outputs than `--address-output-limit` (default 10,000), counted before any output is read. The default comes from the measured cost per output (about 2 µs for `/address`, about 100 µs for `/outputs/<address>`, which asks Bitcoin Core for every output): at half a CPU per request, 10,000 outputs fit into half of the 10 s timeout with room left for index reads that miss the page cache. The derivation is on `CAT21_DEFAULT_ADDRESS_OUTPUT_LIMIT`.
- **Null and unbound outpoint**: `/output/<outpoint>` and `/r/utxo/<outpoint>` answer `400` for them. They collect every lost sat range of the chain; upstream ord already refuses them in `POST /outputs` (ordinals/ord#4571).

### Cat Preview + Traits

- **Preview**: `PreviewCat21Html` renders the cat SVG client-side via `cat21.js`, using `SHA256(txId + blockHash)` and fee rate
- **Traits**: `inscription.html` includes a `#cat21-traits` div with data attributes; `cat21-traits.js` computes and renders traits via DOM API

### Static Assets

- `static/cat21-page.css` — orange theme, Public Pixel font, nav styling
- `static/cat21-traits.css` + `cat21-traits.js` — trait display on inscription page
- `static/cat21.js`: cat SVG generation, a vendored ordpool-parser bundle pinned by content: git blob `fedcb60ba0759a6bdb594f16125301cebe2308f2`, SHA-256 `ccff618b24541ca172cbf31e4e3c77333e85a190f6e3559f0d8c60acb6db97dc`. Its output matches ordpool-parser `24b9177cf9aeac915a1bc038160141995d81d05d` (see `docs/cat21-mapping.md`, CAT-10). Replace it only with a bundle built from a named parser sha, and record the new hashes and sha here
- `static/cat21-logo.svg`, `static/cats.svg`, `static/ordpool-logo.png` — nav icons (middleware swaps `images.svg` → `cats.svg`)
- `static/preview-cat21.css` — orange background for cat previews

## Changes Pending Upstream

Commits on `index-cat21` that change stock ord behaviour, independent of `--index-cat21`, and are offered upstream. Drop or replace each one at the next upstream merge, depending on what upstream did.

- **Inscription history** (`--index-inscription-history`, commit "Record inscription history with --index-inscription-history"). One row per creation and transfer, written in `update_inscription_location` into the index's write transaction, so a crash or reorg drops a row only together with its block. A row names only where the inscription went; where it came from is the inscription's previous row. Shown on `/tx/<txid>` ("Cat Moves" in cat mode) and `/inscription/<id>`, and under `/history/{inscription,tx,address}/...` as HTML and JSON. An index built without the option refuses to open with it; `ord index backfill-history` adds the history to such an index by indexing its blocks again into a second index that holds only inscriptions and their history, checking that both agree on every inscription, and copying the rows over (`--prepare` does the bulk while ord keeps running; the final run needs ord stopped, rolls the index back to its oldest savepoint and writes the history at that height, so a reorg never restores a state without it; commit "Backfill inscription history into an existing index", `tests/cat21.rs` `backfilled_cat_history_matches_recorded_cat_history`). With `--index-cat21` the rows are the cats' mints, moves and bonus mints (`tests/cat21.rs` `cat_moves_are_recorded_with_inscription_history`). Fork-only on top: `/history/cat/` maps to `/history/inscription/`, and "current owner" renames only the cat's own address row, not the rows of a moves list (`cat_history_links_resolve_and_only_the_owner_row_is_current_owner`). Proposed upstream for ordinals/ord#2984.

The ord binary on the production server is built from an older `index-cat21` whose `ord wallet offer accept` takes a single `--inscription` and accepts further inscriptions on the same sat (`a4661e9f`). The production server does not run `offer accept`, so the index and the server's answers are unaffected by it.

## Wallet: `offer accept` and cats

`ord wallet offer accept` behaves as in ordinals/ord#4590: every inscription on the outgoing input must be passed with `--inscription`, and every passed one must be on it. With `--index-cat21` the wallet reads the input's inscriptions from the cat server (`POST /outputs`, run through `cat21_decat_json`), and in that index the inscriptions are the cats. A cat UTXO that also carries a bonus cat therefore needs both cat ids; a missing one is refused with `unexpected outgoing inscription <id>`. Real inscriptions are not indexed in this mode, so they are not part of the check. Pinned by `tests/cat21.rs` `offer_accept_for_cat_utxo_with_bonus_cat_names_both_cats` and `offer_accept_for_cat_utxo_with_bonus_cat_refuses_an_unnamed_cat`.

## Inspiration

Discovered from the Labitbu project (`labitbu/pathologies`), which uses the same fake inscription trick to index WebP images embedded in Taproot control blocks. Their detection parses 4129-byte witness items for a NUMS key. CAT-21 detection checks `nLockTime == 21`.
