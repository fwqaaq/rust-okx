<div align="center">

<p>
  <img src="assets/banner.svg" alt="rust-okx Banner" width="100%" />
</p>

# rust-okx

**Typed async Rust SDK for the [OKX V5 API](https://www.okx.com/docs-v5/en/).**

<p>
  <a href="https://crates.io/crates/rust-okx"><img src="https://img.shields.io/crates/v/rust-okx?style=flat-square&logo=rust&logoColor=white" alt="crates.io" /></a>
  <a href="https://docs.rs/rust-okx"><img src="https://img.shields.io/docsrs/rust-okx?style=flat-square&logo=docsdotrs&logoColor=white" alt="docs.rs" /></a>
  <img src="https://img.shields.io/badge/rust-2024%20(MSRV%201.85%2B)-orange?style=flat-square&logo=rust&logoColor=white" alt="Rust 2024 Edition, MSRV 1.85+" />
  <img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-lightgrey?style=flat-square" alt="License MIT or Apache-2.0" />
  <img src="https://img.shields.io/badge/http-reqwest%20(default)-green?style=flat-square" alt="Default HTTP transport reqwest" />
  <img src="https://img.shields.io/badge/ws-tokio--tungstenite%20(optional)-008080?style=flat-square" alt="Optional WebSocket transport tokio-tungstenite" />
</p>

<p>
  <a href="#highlights">✨ Highlights</a> ·
  <a href="#installation">📦 Installation</a> ·
  <a href="#quick-start">🚀 Quick Start</a> ·
  <a href="#api-coverage">📡 API Coverage</a> ·
  <a href="#migration-notes">🔄 Migration Notes</a> ·
  <a href="#examples--testing">🧪 Examples &amp; Testing</a> ·
  <a href="#contributing--license">🤝 Contributing</a>
</p>

</div>

---

> [!TIP]
> **Status (`0.8.0`):** `rust-okx` implements **410 REST endpoints** across **18 API modules** alongside an optional typed WebSocket client (`public`, `private`, and `business` streams). Public REST and WebSocket coverage is actively expanding; API details may still evolve prior to `1.0`.

<a id="highlights"></a>

## ✨ Highlights

- **🏗️ Three-layer SDK architecture:** Typed request/response models (`src/api/`), HMAC-SHA256 request signing (`Credentials`), and a pluggable `Transport` trait backed by `ReqwestTransport` by default.
- **🌐 Full-breadth OKX V5 coverage:** Market data, public reference data, trading, account, funding, convert, finance, sub-accounts, copy trading, trading bots, trading data, RFQ, spread trading, affiliate, GLP/GLP-C, fiat, status, and support announcements.
- **📡 Typed WebSocket streaming:** Optional `websocket` feature (`OkxWs`, `WsChannelGroup`, `WsEvent`, typed `Push` parsers) including `books-rpi` (`RpiOrderBook`) and `bbo-rpi-tbt`.
- **🗺️ Regional routing & demo trading:** First-class support for `OkxRegion::Global`, `OkxRegion::Us`, `OkxRegion::Eea`, custom base URLs, and OKX simulated trading (`x-simulated-trading`).
- **🔢 Lossless numbers & explicit errors:** Decimal/numeric string values preserved via `NumberString` (with optional `rust-decimal` conversion) and typed `RestError` / `WsError` matching.

<a id="installation"></a>

## 📦 Installation

Add `rust-okx` to your `Cargo.toml` (MSRV: Rust `1.85`, edition `2024`):

```toml
[dependencies]
rust-okx = "0.8.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Enable the optional `websocket` feature when streaming market, business, or private account channels:

```toml
[dependencies]
rust-okx = { version = "0.8.0", features = ["websocket"] }
```

### Feature Flags

| Feature | Default | Purpose |
| :--- | :---: | :--- |
| `reqwest` | Yes | Built-in HTTPS `ReqwestTransport` |
| `websocket` | No | Typed `OkxWs` WebSocket client (`tokio-tungstenite`) and channel helpers |
| `rust-decimal` | No | Lossless `NumberString` conversion to `rust_decimal::Decimal` |
| `cli` | No | Builds the `okx-cli` terminal client (`src/bin/okx_cli/`) |

<a id="quick-start"></a>

## 🚀 Quick Start

### Public REST

Public market and reference endpoints do not require credentials:

```rust
use rust_okx::{Credentials, OkxClient, api::market::InstIdRequest};

#[tokio::main]
async fn main() -> Result<(), rust_okx::Error> {
    let client = OkxClient::builder().build();
    let ticker = client.market().get_ticker(&InstIdRequest::new("BTC-USDT")).await?;
    println!("BTC-USDT last price: {}", ticker[0].last.as_str());
    Ok(())
}
```

### Authenticated REST

Authenticated endpoints require an OKX API key, secret, and passphrase:

```rust
use rust_okx::{Credentials, OkxClient, api::account::BalanceRequest};

#[tokio::main]
async fn main() -> Result<(), rust_okx::Error> {
    let creds = Credentials::new("key", "secret", "passphrase");
    let client = OkxClient::builder().credentials(creds).build();
    let balances = client.account().get_balance(BalanceRequest::default()).await?;
    println!("total equity: {}", balances[0].total_eq.as_str());
    Ok(())
}
```

### Demo Trading

OKX demo trading uses separate simulated-trading credentials; `.demo_trading(true)` injects `x-simulated-trading: 1`:

```rust
use rust_okx::{Credentials, OkxClient};

let creds = Credentials::new("demo-key", "demo-secret", "demo-passphrase");
let client = OkxClient::builder()
    .credentials(creds)
    .demo_trading(true)
    .build();
```

> [!TIP]
> Verify every flow against OKX demo trading (`.demo_trading(true)`) before using live credentials.

### Regional API Domains

The default host is the global OKX domain (`https://www.okx.com`). Regional accounts can select a matching `OkxRegion` or override the base URL:

```rust
use rust_okx::{OkxClient, OkxRegion};

let us_client = OkxClient::builder().region(OkxRegion::Us).build();   // https://us.okx.com
let eea_client = OkxClient::builder().region(OkxRegion::Eea).build(); // https://eea.okx.com
```

### WebSocket Streaming

With `features = ["websocket"]`, subscribe to public, business, or private channels and match typed push events:

```rust
use rust_okx::ws::{OkxWs, WsEvent, channels::market};

#[tokio::main]
async fn main() -> Result<(), rust_okx::Error> {
    let mut ws = OkxWs::public().connect().await?;
    ws.subscribe(&[
        market::tickers("BTC-USDT"),
        market::books_rpi("BTC-USDT"),
        market::bbo_rpi_tbt("BTC-USDT"),
    ])
    .await?;

    while let Some(event) = ws.next_event().await? {
        if let WsEvent::Push(push) = event {
            println!("channel={} data={}", push.arg.channel, push.raw_data().len());
        }
    }
    Ok(())
}
```

> [!NOTE]
> Enable `rust_okx::ws::channels::market::books_rpi` (`RpiOrderBook` / `RpiOrderBookUpdate`) and `bbo_rpi_tbt` for OKX Retail Price Improvement (RPI) order books.

<a id="api-coverage"></a>

## 📡 API Coverage (`0.8.0`)

All 18 API modules are exposed via accessor methods on `OkxClient`. See [`TODO.md`](TODO.md) for the complete 410-endpoint inventory and live-test checklist.

### REST Modules (`src/api/`)

| Client Accessor | Module (`src/api/`) | Scope |
| :--- | :--- | :--- |
| `client.market()` | `market` | Tickers, order books (`books-rpi`), candles, trades, block tickers, spread tickers |
| `client.public_data()` | `public_data` | Instruments, funding rates, mark price, `insurance-fund`, `delta-hedge-currencies`, `corporate-actions` |
| `client.account()` | `account` | Balances, positions, leverage, MMP, `activate-feature`, `auto-earn-info`, `liquidity-booster-budget` |
| `client.trade()` | `trade` | Spot/margin/futures/options orders, batch orders, algo orders, easy convert, one-click repay |
| `client.funding()` | `funding` | Currencies, balances, transfers, deposits, withdrawals, `travel-rule/get-locked`, `travel-rule/unlock` |
| `client.convert()` | `convert` | Convert currencies, pairs, quote estimation, trade execution, history |
| `client.finance()` | `finance` | On-chain Earn, Simple Earn, ETH/SOL staking, Dual Investment, Flexible & Fixed Loans |
| `client.sub_account()` | `sub_account` | Sub-account lifecycle, API keys, transfers, bills, entrustment |
| `client.copy_trading()` | `copy_trading` | Lead/copy positions, settings, profit sharing, Signal Clone (`create-sgl-link`) |
| `client.trading_bot()` | `trading_bot` | Grid, recurring buy, signal bots, DCA |
| `client.trading_data()` | `trading_data` | Long/short ratios, open interest, taker volume, options & support coin data |
| `client.rfq()` | `rfq` | Block trading counterparties, quotes, RFQs, public trades, MMP |
| `client.spread()` | `spread` | Spread trading books, orders, trades, candles |
| `client.affiliate()` | `affiliate` | CPS + TVB performance summaries, tier breakdown, invitees (`uid` / `join_time_*` / `period_type`), invitee relation, links, sub-affiliates |
| `client.glp()` | `glp` | GLP legacy metrics, GLP v2 (`overview`, `details`, `history/performance`), GLP-C Beta endpoints |
| `client.fiat()` | `fiat` | Fiat deposits, withdrawals, buy/sell quotes, payment methods |
| `client.status()` | `status` | System maintenance status (`GET /api/v5/system/status`) |
| `client.support()` | `support` | Announcements and announcement types |

### WebSocket Channel Groups (`src/ws/channels/`)

| Client Builder | Group | Representative Channels |
| :--- | :--- | :--- |
| `OkxWs::public()` | `public` | `tickers`, `books`, `books5`, `bbo-tbt`, `books-rpi`, `bbo-rpi-tbt`, `trades`, `option-trades`, `call-auction-details` |
| `OkxWs::business()` | `business` | `candle*`, `trades-all`, `orders-algo`, `algo-advance`, `grid-orders-*`, `deposit-info`, `withdrawal-info` |
| `OkxWs::private()` | `private` | `account`, `positions`, `orders`, `balance_and_position`, `liquidation-warning`, plus WS order ops |

### New in `0.8.0` (+7 REST Endpoints)

| Area | Added | Highlights |
| :--- | :---: | :--- |
| Affiliate CPS | +1 REST | `invitee/relation`; invitee-list `keyword` removed (breaking), `limit` max `1000` |
| Affiliate TVB | +6 REST | `tvb/performance/summary`, `tvb/tier-breakdown`, `tvb/invitee/list`, `tvb/invitee/detail`, `tvb/invitee/relation`, `tvb/link/list` |

### New in `0.7.0` (+20 REST Endpoints, +2 WS Channels)

| Area | Added | Highlights |
| :--- | :---: | :--- |
| Account | +3 REST | `activate-feature`, `auto-earn-info`, `liquidity-booster-budget` |
| Funding / Travel Rule | +2 REST | `travel-rule/get-locked`, `travel-rule/unlock` |
| Market & Public Data | +3 REST | `books-rpi`, `delta-hedge-currencies`, `corporate-actions` |
| Copy Trading | +1 REST | `create-sgl-link` (Signal Clone) |
| GLP & GLP-C | +11 REST | GLP v2 (`overview`, `details`, `history/performance`) + GLP-C Beta |
| WebSocket RPI | +2 channels | `books-rpi`, `bbo-rpi-tbt` |

<details>
<summary>Expand for the full endpoint list</summary>

- **Account (+3):**
  - `POST /api/v5/account/activate-feature` (`Account::activate_feature`) — activates Crypto-USDC spot trading on demand when order placement returns `54109`
  - `GET /api/v5/account/auto-earn-info` (`Account::get_auto_earn_info`)
  - `GET /api/v5/account/liquidity-booster-budget` (`Account::get_liquidity_booster_budget`)
- **Funding / Travel Rule (+2):**
  - `GET /api/v5/asset/travel-rule/get-locked` (`Funding::get_locked_travel_rule_deposits`)
  - `POST /api/v5/asset/travel-rule/unlock` (`Funding::unlock_travel_rule_deposit`)
- **Market & Public Data (+3):**
  - `GET /api/v5/market/books-rpi` (`Market::get_rpi_orderbook`, superseding retired `books-elp`)
  - `GET /api/v5/public/delta-hedge-currencies` (`PublicData::get_delta_hedge_currencies`)
  - `GET /api/v5/public/corporate-actions` (`PublicData::get_corporate_actions`)
- **Copy Trading (+1):**
  - `POST /api/v5/copytrade/create-sgl-link` (`CopyTrading::create_signal_link`)
- **GLP & GLP-C (+11, `client.glp()`):**
  - Legacy (OKX Deprecated): `GET /api/v5/users/glp/todayperformance`, `GET /api/v5/users/glp/historicalperformance`
  - GLP v2: `GET /api/v5/users/glp/v2/overview`, `GET /api/v5/users/glp/v2/details`, `GET /api/v5/users/glp/v2/history/performance`
  - GLP-C (Beta): `GET /api/v5/users/glp-c/instruments`, `POST /api/v5/users/glp-c/enroll-instruments`, `GET /api/v5/users/glp-c/enroll/stats`, `GET /api/v5/users/glp-c/quote-assessment/minute`, `GET /api/v5/users/glp-c/quote-assessment/hour/instrument`, `GET /api/v5/users/glp-c/quote-assessment/hour/summary`
- **WebSocket RPI (+2):** `books-rpi` and `bbo-rpi-tbt` in `rust_okx::ws::channels::market`.

</details>

<a id="migration-notes"></a>

## 🔄 Migration Notes (`0.7.0` -> `0.8.0`)

> [!IMPORTANT]
> **Breaking change in `0.8.0`:** `InviteeListRequest.keyword` is removed. OKX retired the CPS invitee-list `keyword` parameter on `2026-12-07` and rejects requests containing it; use `uid` for exact UID lookup (channel-name search is not supported). `SubAffiliateListRequest.keyword` is unaffected.

- **Affiliate CPS/TVB catch-up (`2026-12-07`):**
  - Added `Affiliate::get_invitee_relation` (`GET /api/v5/affiliate/invitee/relation`) and the full TVB set: `get_tvb_performance_summary`, `get_tvb_tier_breakdown`, `get_tvb_invitees`, `get_tvb_invitee_detail`, `get_tvb_invitee_relation`, `get_tvb_links`.
  - CPS invitee-list `limit` maximum raised from `100` to `1000` (default remains `100`); `InviteeDetail.affiliate_code` is now the attributed channel name (falls back to the channel ID, empty when none).
  - CPS/TVB data-query endpoints reject unknown query parameters; `begin`/`end` must be supplied together and only with `periodType=custom` or `periodType` omitted.

## 🔄 Migration Notes (`0.6.5` -> `0.7.0`)

> [!IMPORTANT]
> **Breaking changes in `0.7.0`:** the WebSocket default port moved from `:8443` to `443`, and ELP was replaced by RPI (`OrderType::Elp` → `OrderType::Rpi`, `books-elp` → `books-rpi`). Crypto-USD spot instruments migrated to Crypto-USDC. See the details below.

- **WebSocket port `:8443` retired:** Default WebSocket URLs now connect on port `443` (`wss://{host}/ws/v5/{group}` for production and `wss://wspap.okx.com/ws/v5/{group}` for demo).
- **ELP -> RPI migration (`2026-11-05`):**
  - `OrderType::Elp` is retired in favor of `OrderType::Rpi`.
  - `PlaceOrderRequest` and `AmendOrderRequest` now expose `.rpi_taker_access(bool)` and `.rpi_px_round(bool)` (replacing `elp_taker_access` / `elp_px_round`).
  - `FeeGroup::elp_maker` is `#[deprecated]` in favor of `FeeGroup::rpi_maker`.
  - `Instrument` adds `rpi_min_level` and `rpi_min_px_band`.
  - `books-elp` is superseded by `books-rpi` (`RpiOrderBook` / `RpiOrderBookUpdate` / `RpiBookLevel`) and `bbo-rpi-tbt`.
- **Crypto-USD -> Crypto-USDC spot migration (`2026-09-30`):**
  - Legacy Crypto-USD spot instruments have been delisted/migrated to Crypto-USDC; prefer Crypto-USDC instruments (or `"USDC"`) by default.
  - Inspect `Instrument::trade_quote_ccy_list` for supported quote currencies and pass `PlaceOrderRequest::trade_quote_ccy("USD")` explicitly when continuing to trade USD; if order placement returns OKX error `54109`, call `client.account().activate_feature(&ActivateFeatureRequest)` once and retry.
- **Security Fund response rework (`2026-12-01`):**
  - `GET /api/v5/public/insurance-fund` (`InsuranceFund` / `InsuranceFundDetail`) is restructured around `total`, `inst_family`, `inst_type`, and `details` (`balance`, `amt`, `ccy`, `fund_type`, `ts`), replacing retired `platform_revenue` and ADL fields with a 30-day window.
- **Affiliate filters (`2026-08-03`):**
  - `InviteeListRequest` adds `uid`, `join_time_begin`, and `join_time_end`.
  - `InviteeDetailRequest` adds `period_type`, and `InviteeDetail` adds `vol_period`.
- **SBE binary WebSocket (`trade-sbe` / `private-sbe`):**
  - Deferred to a separate future milestone (XML schema codegen, binary frame codecs, HTTP Upgrade auth, and OKX's 500 connections / 5 min / IP rate limit). REST and JSON WebSocket clients are unaffected.

<a id="examples--testing"></a>

## 🧪 Examples & Testing

### Examples

Copy `.env.example` to `.env` for authenticated examples, then run:

```bash
# REST examples
cargo run --example trade_live
cargo run --example funding
cargo run --example login
cargo run --example dca_bot

# WebSocket examples (requires --features websocket)
cargo run --features websocket --example ws_public
cargo run --features websocket --example ws_private
cargo run --features websocket --example ws_business
```

### Tests

Most unit and mock tests run offline with `MockTransport` (zero network or credentials required). Live integration tests are `#[ignore]`d unless credentials are configured (see [`.env.example`](.env.example)), and mutation tests stay disabled unless `OKX_ENABLE_MUTATION=1` is explicitly set:

```bash
# Offline unit & mock tests
cargo test
cargo test --features websocket
cargo test --no-default-features --lib

# Full workspace compilation & tests (including okx-cli)
cargo test --all-features

# Live read-only tests (requires .env / API credentials)
cargo test --features websocket --test '*' -- --ignored
```

<a id="contributing--license"></a>

## 🤝 Contributing & License

- See [`CONTRIBUTING.md`](CONTRIBUTING.md) for endpoint PR conventions, `MockTransport` unit test guidelines, `cargo doc` expectations, and integration test rules.
- See [`TODO.md`](TODO.md) for the endpoint backlog, `2026-06-17` audit baseline, and `tests/api_coverage.rs` alignment notes.
- Licensed under the [MIT](LICENSE) license (`MIT OR Apache-2.0` in `Cargo.toml`).

> [!CAUTION]
> **Disclaimer:** This is an unofficial SDK and is not affiliated with OKX. Trading carries financial risk; verify your flows against OKX demo trading (`.demo_trading(true)`) before using live credentials.
