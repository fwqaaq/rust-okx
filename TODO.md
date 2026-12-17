# OKX Global API Implementation TODO

> Audit snapshot: 2026-06-17
>
> Scope: REST endpoints present in the live OKX Global API guide (`https://www.okx.com/docs-v5/en/`) on 2026-06-17.
> Historical changelog entries, endpoints explicitly marked offline/decommissioned, regional-only catalogs, and announced-but-not-live endpoints are excluded.
> WebSocket channels and WebSocket order operations are intentionally excluded because they use channel/op names rather than HTTP method + path.
>
> Completion rule: an endpoint is checked only when the repository exposes a callable Rust method that sends that exact HTTP method and path. A constant, model, test stub, or WebSocket operation alone does not count.
>
> Progress (2026-06-17 baseline): **383/383 (100.0%)**
>
> Post-2026-06-17 catch-up (`TASK-008`, synced with OKX docs up to 2026-12-01): **+20 REST endpoints** implemented (**403** total REST endpoints) plus **+2 WebSocket RPI channels** (`books-rpi`, `bbo-rpi-tbt`). See [Post-2026-06-17 Catch-up & `api_coverage` Alignment](#post-2026-06-17-catch-up--api_coverage-alignment) below.
>
> Affiliate catch-up (synced with the OKX `2026-12-07` Affiliate API updates): **+7 REST endpoints** implemented (**410** total REST endpoints): CPS invitee relation plus the full TVB set (performance summary, tier-breakdown, invitee list/detail/relation, link list). The CPS invitee-list `keyword` parameter was removed by OKX (requests containing it are rejected) and dropped from `InviteeListRequest`; `limit` maximum raised to `1000`.

## Account

- [x] GET /api/v5/account/instruments
- [x] GET /api/v5/account/balance
- [x] GET /api/v5/account/positions
- [x] GET /api/v5/account/positions-history
- [x] GET /api/v5/account/account-position-risk
- [x] GET /api/v5/account/bills
- [x] GET /api/v5/account/bills-archive
- [x] POST /api/v5/account/bills-history-archive
- [x] GET /api/v5/account/bills-history-archive
- [x] GET /api/v5/account/subtypes
- [x] GET /api/v5/account/config
- [x] POST /api/v5/account/set-position-mode
- [x] POST /api/v5/account/set-leverage
- [x] GET /api/v5/account/max-size
- [x] GET /api/v5/account/max-avail-size
- [x] POST /api/v5/account/position/margin-balance
- [x] GET /api/v5/account/leverage-info
- [x] GET /api/v5/account/adjust-leverage-info
- [x] GET /api/v5/account/max-loan
- [x] GET /api/v5/account/trade-fee
- [x] GET /api/v5/account/interest-accrued
- [x] GET /api/v5/account/interest-rate
- [x] GET /api/v5/account/max-withdrawal
- [x] GET /api/v5/account/interest-limits
- [x] POST /api/v5/account/spot-manual-borrow-repay
- [x] POST /api/v5/account/set-auto-repay
- [x] GET /api/v5/account/spot-borrow-repay-history
- [x] POST /api/v5/account/set-auto-earn
- [x] POST /api/v5/account/set-greeks
- [x] GET /api/v5/account/greeks
- [x] POST /api/v5/account/set-isolated-mode
- [x] POST /api/v5/account/simulated_margin
- [x] GET /api/v5/account/position-tiers
- [x] GET /api/v5/account/risk-state
- [x] POST /api/v5/account/set-riskOffset-amt
- [x] POST /api/v5/account/set-auto-loan
- [x] POST /api/v5/account/set-account-level
- [x] POST /api/v5/account/activate-option
- [x] POST /api/v5/account/set-collateral-assets
- [x] GET /api/v5/account/collateral-assets
- [x] GET /api/v5/account/precheck-set-delta-neutral
- [x] POST /api/v5/account/position-builder
- [x] POST /api/v5/account/move-positions
- [x] GET /api/v5/account/move-positions-history
- [x] POST /api/v5/account/set-settle-currency
- [x] POST /api/v5/account/set-fee-type
- [x] GET /api/v5/account/mmp-config
- [x] POST /api/v5/account/mmp-config
- [x] POST /api/v5/account/mmp-reset
- [x] POST /api/v5/account/demo-adjust-balance
- [x] GET /api/v5/account/set-account-switch-precheck
- [x] POST /api/v5/account/account-level-switch-preset
- [x] POST /api/v5/account/position-builder-graph
- [x] POST /api/v5/account/set-trading-config

<!-- Account: 54/54 implemented -->

## Trade

- [x] POST /api/v5/trade/order
- [x] POST /api/v5/trade/batch-orders
- [x] POST /api/v5/trade/cancel-order
- [x] POST /api/v5/trade/cancel-batch-orders
- [x] POST /api/v5/trade/amend-order
- [x] POST /api/v5/trade/amend-batch-orders
- [x] POST /api/v5/trade/close-position
- [x] GET /api/v5/trade/order
- [x] GET /api/v5/trade/orders-pending
- [x] GET /api/v5/trade/orders-history
- [x] GET /api/v5/trade/orders-history-archive
- [x] GET /api/v5/trade/fills
- [x] GET /api/v5/trade/fills-history
- [x] POST /api/v5/trade/cancel-all-after
- [x] GET /api/v5/trade/account-rate-limit
- [x] POST /api/v5/trade/order-precheck
- [x] POST /api/v5/trade/mass-cancel
- [x] GET /api/v5/trade/easy-convert-currency-list
- [x] POST /api/v5/trade/easy-convert
- [x] GET /api/v5/trade/easy-convert-history
- [x] GET /api/v5/trade/one-click-repay-currency-list
- [x] POST /api/v5/trade/one-click-repay
- [x] GET /api/v5/trade/one-click-repay-history
- [x] GET /api/v5/trade/one-click-repay-currency-list-v2
- [x] POST /api/v5/trade/one-click-repay-v2
- [x] GET /api/v5/trade/one-click-repay-history-v2

<!-- Trade: 26/26 implemented -->

## Algo Trading

- [x] POST /api/v5/trade/order-algo
- [x] POST /api/v5/trade/cancel-algos
- [x] POST /api/v5/trade/amend-algos
- [x] GET /api/v5/trade/order-algo
- [x] GET /api/v5/trade/orders-algo-pending
- [x] GET /api/v5/trade/orders-algo-history

<!-- Algo Trading: 6/6 implemented -->

## Market Data

- [x] GET /api/v5/market/tickers
- [x] GET /api/v5/market/ticker
- [x] GET /api/v5/market/index-tickers
- [x] GET /api/v5/market/books
- [x] GET /api/v5/market/books-full
- [x] GET /api/v5/market/candles
- [x] GET /api/v5/market/history-candles
- [x] GET /api/v5/market/index-candles
- [x] GET /api/v5/market/history-index-candles
- [x] GET /api/v5/market/mark-price-candles
- [x] GET /api/v5/market/history-mark-price-candles
- [x] GET /api/v5/market/trades
- [x] GET /api/v5/market/history-trades
- [x] GET /api/v5/market/platform-24-volume
- [x] GET /api/v5/market/index-components
- [x] GET /api/v5/market/exchange-rate
- [x] GET /api/v5/market/block-ticker
- [x] GET /api/v5/market/block-tickers
- [x] GET /api/v5/market/option/instrument-family-trades
- [x] GET /api/v5/market/call-auction-details
- [x] GET /api/v5/market/books-sbe
- [x] GET /api/v5/market/sprd-candles
- [x] GET /api/v5/market/sprd-history-candles
- [x] GET /api/v5/market/sprd-ticker

<!-- Market Data: 24/24 implemented -->
<!-- open-oracle is excluded: OKX took the endpoint offline on 2025-01-07. -->

## Public Data

- [x] GET /api/v5/public/instruments
- [x] GET /api/v5/public/time
- [x] GET /api/v5/public/open-interest
- [x] GET /api/v5/public/funding-rate
- [x] GET /api/v5/public/funding-rate-history
- [x] GET /api/v5/public/price-limit
- [x] GET /api/v5/public/mark-price
- [x] GET /api/v5/public/estimated-price
- [x] GET /api/v5/public/delivery-exercise-history
- [x] GET /api/v5/public/position-tiers
- [x] GET /api/v5/public/interest-rate-loan-quota
- [x] GET /api/v5/public/underlying
- [x] GET /api/v5/public/insurance-fund
- [x] GET /api/v5/public/opt-summary
- [x] GET /api/v5/public/convert-contract-coin
- [x] GET /api/v5/public/discount-rate-interest-free-quota
- [x] GET /api/v5/public/instrument-tick-bands
- [x] GET /api/v5/public/option-trades
- [x] GET /api/v5/public/market-data-history
- [x] GET /api/v5/public/economic-calendar
- [x] GET /api/v5/public/premium-history
- [x] GET /api/v5/public/event-contract/series
- [x] GET /api/v5/public/event-contract/events
- [x] GET /api/v5/public/event-contract/markets
- [x] GET /api/v5/public/block-trades
- [x] GET /api/v5/public/estimated-settlement-info
- [x] GET /api/v5/public/mm-instrument-types
- [x] GET /api/v5/public/settlement-history

<!-- Public Data: 28/28 implemented -->

## Trading Data

- [x] GET /api/v5/rubik/stat/trading-data/support-coin
- [x] GET /api/v5/rubik/stat/taker-volume
- [x] GET /api/v5/rubik/stat/margin/loan-ratio
- [x] GET /api/v5/rubik/stat/contracts/long-short-account-ratio
- [x] GET /api/v5/rubik/stat/contracts/long-short-account-ratio-contract
- [x] GET /api/v5/rubik/stat/contracts/open-interest-volume
- [x] GET /api/v5/rubik/stat/contracts/open-interest-history
- [x] GET /api/v5/rubik/stat/option/open-interest-volume
- [x] GET /api/v5/rubik/stat/option/open-interest-volume-ratio
- [x] GET /api/v5/rubik/stat/option/open-interest-volume-expiry
- [x] GET /api/v5/rubik/stat/option/open-interest-volume-strike
- [x] GET /api/v5/rubik/stat/option/taker-block-volume
- [x] GET /api/v5/rubik/stat/contracts/long-short-account-ratio-contract-top-trader
- [x] GET /api/v5/rubik/stat/contracts/long-short-position-ratio-contract-top-trader
- [x] GET /api/v5/rubik/stat/taker-volume-contract

<!-- Trading Data: 15/15 implemented -->

## Funding Account

- [x] GET /api/v5/asset/currencies
- [x] GET /api/v5/asset/balances
- [x] GET /api/v5/asset/non-tradable-assets
- [x] GET /api/v5/asset/asset-valuation
- [x] POST /api/v5/asset/transfer
- [x] GET /api/v5/asset/transfer-state
- [x] GET /api/v5/asset/bills
- [x] GET /api/v5/asset/bills-history
- [x] GET /api/v5/asset/deposit-address
- [x] GET /api/v5/asset/deposit-history
- [x] POST /api/v5/asset/withdrawal
- [x] POST /api/v5/asset/cancel-withdrawal
- [x] GET /api/v5/asset/withdrawal-history
- [x] GET /api/v5/asset/deposit-withdraw-status
- [x] GET /api/v5/asset/exchange-list
- [x] POST /api/v5/asset/monthly-statement
- [x] GET /api/v5/asset/monthly-statement
- [x] GET /api/v5/asset/deposit-lightning
- [x] POST /api/v5/asset/withdrawal-lightning

<!-- Funding Account: 19/19 implemented -->

## Convert

- [x] GET /api/v5/asset/convert/currencies
- [x] GET /api/v5/asset/convert/currency-pair
- [x] POST /api/v5/asset/convert/estimate-quote
- [x] POST /api/v5/asset/convert/trade
- [x] GET /api/v5/asset/convert/history

<!-- Convert: 5/5 implemented -->

## Fiat

- [x] GET /api/v5/fiat/deposit-payment-methods
- [x] GET /api/v5/fiat/withdrawal-payment-methods
- [x] POST /api/v5/fiat/create-withdrawal
- [x] POST /api/v5/fiat/cancel-withdrawal
- [x] GET /api/v5/fiat/withdrawal-order-history
- [x] GET /api/v5/fiat/withdrawal
- [x] GET /api/v5/fiat/deposit-order-history
- [x] GET /api/v5/fiat/deposit
- [x] GET /api/v5/fiat/buy-sell/currencies
- [x] GET /api/v5/fiat/buy-sell/currency-pair
- [x] POST /api/v5/fiat/buy-sell/quote
- [x] POST /api/v5/fiat/buy-sell/trade
- [x] GET /api/v5/fiat/buy-sell/history

<!-- Fiat: 13/13 implemented -->

## Sub-account

- [x] GET /api/v5/users/subaccount/list
- [x] POST /api/v5/users/subaccount/create-subaccount
- [x] POST /api/v5/users/subaccount/apikey
- [x] GET /api/v5/users/subaccount/apikey
- [x] POST /api/v5/users/subaccount/modify-apikey
- [x] POST /api/v5/users/subaccount/delete-apikey
- [x] GET /api/v5/account/subaccount/balances
- [x] GET /api/v5/asset/subaccount/balances
- [x] GET /api/v5/account/subaccount/max-withdrawal
- [x] GET /api/v5/asset/subaccount/bills
- [x] GET /api/v5/asset/subaccount/managed-subaccount-bills
- [x] POST /api/v5/asset/subaccount/transfer
- [x] POST /api/v5/users/subaccount/set-transfer-out
- [x] GET /api/v5/users/entrust-subaccount-list

<!-- Sub-account: 14/14 implemented -->

## Financial Product — On-chain Earn

- [x] GET /api/v5/finance/staking-defi/offers
- [x] POST /api/v5/finance/staking-defi/purchase
- [x] POST /api/v5/finance/staking-defi/redeem
- [x] POST /api/v5/finance/staking-defi/cancel
- [x] GET /api/v5/finance/staking-defi/orders-active
- [x] GET /api/v5/finance/staking-defi/orders-history

<!-- Financial Product — On-chain Earn: 6/6 implemented -->

## Financial Product — Simple Earn Flexible

- [x] GET /api/v5/finance/savings/balance
- [x] POST /api/v5/finance/savings/purchase-redempt
- [x] POST /api/v5/finance/savings/set-lending-rate
- [x] GET /api/v5/finance/savings/lending-history
- [x] GET /api/v5/finance/savings/lending-rate-summary
- [x] GET /api/v5/finance/savings/lending-rate-history

<!-- Financial Product — Simple Earn Flexible: 6/6 implemented -->

## Financial Product — ETH Staking

- [x] GET /api/v5/finance/staking-defi/eth/product-info
- [x] POST /api/v5/finance/staking-defi/eth/purchase
- [x] POST /api/v5/finance/staking-defi/eth/redeem
- [x] POST /api/v5/finance/staking-defi/eth/cancel-redeem
- [x] GET /api/v5/finance/staking-defi/eth/balance
- [x] GET /api/v5/finance/staking-defi/eth/purchase-redeem-history
- [x] GET /api/v5/finance/staking-defi/eth/apy-history

<!-- Financial Product — ETH Staking: 7/7 implemented -->

## Financial Product — SOL Staking

- [x] GET /api/v5/finance/staking-defi/sol/product-info
- [x] POST /api/v5/finance/staking-defi/sol/purchase
- [x] POST /api/v5/finance/staking-defi/sol/redeem
- [x] GET /api/v5/finance/staking-defi/sol/balance
- [x] GET /api/v5/finance/staking-defi/sol/purchase-redeem-history
- [x] GET /api/v5/finance/staking-defi/sol/apy-history

<!-- Financial Product — SOL Staking: 6/6 implemented -->

## Financial Product — Dual Investment

- [x] GET /api/v5/finance/sfp/dcd/currency-pair
- [x] GET /api/v5/finance/sfp/dcd/products
- [x] POST /api/v5/finance/sfp/dcd/quote
- [x] POST /api/v5/finance/sfp/dcd/trade
- [x] POST /api/v5/finance/sfp/dcd/redeem-quote
- [x] POST /api/v5/finance/sfp/dcd/redeem
- [x] GET /api/v5/finance/sfp/dcd/order-status
- [x] GET /api/v5/finance/sfp/dcd/order-history

<!-- Financial Product — Dual Investment: 8/8 implemented -->

## Financial Product — Stable Rewards

<!-- Decommissioned by OKX: quote, trade, subscribe-redeem-history -->

- [x] GET /api/v5/finance/stable-rewards/product-info
- [x] GET /api/v5/finance/stable-rewards/balance
- [x] GET /api/v5/finance/stable-rewards/apy-history

<!-- Financial Product — Stable Rewards: 3/3 implemented -->

## Financial Product — OKUSD

- [x] GET /api/v5/finance/okusd/limits
- [x] POST /api/v5/finance/okusd/subscribe
- [x] POST /api/v5/finance/okusd/redeem

<!-- Financial Product — OKUSD: 3/3 implemented -->

## Loan — Flexible Loan

- [x] GET /api/v5/finance/flexible-loan/borrow-currencies
- [x] GET /api/v5/finance/flexible-loan/collateral-assets
- [x] POST /api/v5/finance/flexible-loan/max-loan
- [x] GET /api/v5/finance/flexible-loan/max-collateral-redeem-amount
- [x] POST /api/v5/finance/flexible-loan/adjust-collateral
- [x] GET /api/v5/finance/flexible-loan/loan-info
- [x] GET /api/v5/finance/flexible-loan/loan-history
- [x] GET /api/v5/finance/flexible-loan/interest-accrued

<!-- Loan — Flexible Loan: 8/8 implemented -->

## Block Trading / RFQ

<!-- Undocumented legacy aliases excluded: quote-products, set-quote-products -->

- [x] GET /api/v5/rfq/counterparties
- [x] POST /api/v5/rfq/create-rfq
- [x] POST /api/v5/rfq/cancel-rfq
- [x] POST /api/v5/rfq/cancel-batch-rfqs
- [x] POST /api/v5/rfq/cancel-all-rfqs
- [x] POST /api/v5/rfq/execute-quote
- [x] POST /api/v5/rfq/create-quote
- [x] POST /api/v5/rfq/cancel-quote
- [x] POST /api/v5/rfq/cancel-batch-quotes
- [x] POST /api/v5/rfq/cancel-all-quotes
- [x] GET /api/v5/rfq/rfqs
- [x] GET /api/v5/rfq/quotes
- [x] GET /api/v5/rfq/trades
- [x] GET /api/v5/rfq/public-trades
- [x] GET /api/v5/rfq/maker-instrument-settings
- [x] POST /api/v5/rfq/maker-instrument-settings
- [x] GET /api/v5/rfq/mmp-config
- [x] POST /api/v5/rfq/mmp-config
- [x] POST /api/v5/rfq/mmp-reset
- [x] POST /api/v5/rfq/cancel-all-after

<!-- Block Trading / RFQ: 20/20 implemented -->

## Spread Trading

- [x] GET /api/v5/sprd/spreads
- [x] GET /api/v5/sprd/books
- [x] GET /api/v5/sprd/public-trades
- [x] POST /api/v5/sprd/order
- [x] POST /api/v5/sprd/cancel-order
- [x] POST /api/v5/sprd/cancel-all-after
- [x] POST /api/v5/sprd/mass-cancel
- [x] POST /api/v5/sprd/amend-order
- [x] GET /api/v5/sprd/order
- [x] GET /api/v5/sprd/orders-pending
- [x] GET /api/v5/sprd/orders-history
- [x] GET /api/v5/sprd/orders-history-archive
- [x] GET /api/v5/sprd/trades

<!-- Spread Trading: 13/13 implemented -->
<!-- Note: sprd/ticker, sprd/candles, sprd/history-candles were relocated by OKX to market/sprd-ticker, market/sprd-candles, market/sprd-history-candles (see Market Data). -->

## Trading Bot — Grid

<!-- Undocumented instant-trigger amend/stop paths excluded -->

- [x] POST /api/v5/tradingBot/grid/order-algo
- [x] POST /api/v5/tradingBot/grid/amend-order-algo
- [x] POST /api/v5/tradingBot/grid/stop-order-algo
- [x] GET /api/v5/tradingBot/grid/orders-algo-pending
- [x] GET /api/v5/tradingBot/grid/orders-algo-history
- [x] GET /api/v5/tradingBot/grid/orders-algo-details
- [x] GET /api/v5/tradingBot/grid/sub-orders
- [x] GET /api/v5/tradingBot/grid/positions
- [x] POST /api/v5/tradingBot/grid/close-position
- [x] POST /api/v5/tradingBot/grid/cancel-close-order
- [x] POST /api/v5/tradingBot/grid/withdraw-income
- [x] POST /api/v5/tradingBot/grid/compute-margin-balance
- [x] POST /api/v5/tradingBot/grid/margin-balance
- [x] GET /api/v5/tradingBot/grid/ai-param
- [x] POST /api/v5/tradingBot/grid/min-investment
- [x] POST /api/v5/tradingBot/grid/adjust-investment
- [x] POST /api/v5/tradingBot/grid/order-instant-trigger
- [x] GET /api/v5/tradingBot/grid/grid-quantity
- [x] POST /api/v5/tradingBot/grid/amend-algo-basic-param
- [x] POST /api/v5/tradingBot/grid/copy-order-algo
- [x] GET /api/v5/tradingBot/public/rsi-back-testing

<!-- Trading Bot — Grid: 21/21 implemented -->

## Trading Bot — Recurring Buy

- [x] POST /api/v5/tradingBot/recurring/order-algo
- [x] POST /api/v5/tradingBot/recurring/amend-order-algo
- [x] POST /api/v5/tradingBot/recurring/stop-order-algo
- [x] GET /api/v5/tradingBot/recurring/orders-algo-pending
- [x] GET /api/v5/tradingBot/recurring/orders-algo-history
- [x] GET /api/v5/tradingBot/recurring/orders-algo-details
- [x] GET /api/v5/tradingBot/recurring/sub-orders
- [x] POST /api/v5/tradingBot/recurring/add-investment
- [x] POST /api/v5/tradingBot/recurring/amend-price-range
- [x] POST /api/v5/tradingBot/recurring/amend-recurring-amount
- [x] POST /api/v5/tradingBot/recurring/amend-recurring-time
- [x] POST /api/v5/tradingBot/recurring/pause
- [x] POST /api/v5/tradingBot/recurring/restart

<!-- Trading Bot — Recurring Buy: 13/13 implemented -->

## Trading Bot — Signal

- [x] POST /api/v5/tradingBot/signal/create-signal
- [x] GET /api/v5/tradingBot/signal/signals
- [x] POST /api/v5/tradingBot/signal/order-algo
- [x] POST /api/v5/tradingBot/signal/stop-order-algo
- [x] GET /api/v5/tradingBot/signal/orders-algo-details
- [x] GET /api/v5/tradingBot/signal/orders-algo-pending
- [x] GET /api/v5/tradingBot/signal/orders-algo-history
- [x] GET /api/v5/tradingBot/signal/sub-orders
- [x] POST /api/v5/tradingBot/signal/cancel-sub-order
- [x] GET /api/v5/tradingBot/signal/event-history
- [x] GET /api/v5/tradingBot/signal/positions
- [x] GET /api/v5/tradingBot/signal/positions-history
- [x] POST /api/v5/tradingBot/signal/amendTPSL
- [x] POST /api/v5/tradingBot/signal/close-position
- [x] POST /api/v5/tradingBot/signal/margin-balance
- [x] POST /api/v5/tradingBot/signal/set-instruments
- [x] POST /api/v5/tradingBot/signal/sub-order

<!-- Trading Bot — Signal: 17/17 implemented -->

## Trading Bot — DCA

- [x] POST /api/v5/tradingBot/dca/create
- [x] POST /api/v5/tradingBot/dca/amend-order-algo
- [x] POST /api/v5/tradingBot/dca/stop
- [x] POST /api/v5/tradingBot/dca/margin/add
- [x] POST /api/v5/tradingBot/dca/margin/reduce
- [x] POST /api/v5/tradingBot/dca/orders/manual-buy
- [x] POST /api/v5/tradingBot/dca/settings/reinvestment
- [x] POST /api/v5/tradingBot/dca/settings/take-profit
- [x] GET /api/v5/tradingBot/dca/orders
- [x] GET /api/v5/tradingBot/dca/ongoing-list
- [x] GET /api/v5/tradingBot/dca/history-list
- [x] GET /api/v5/tradingBot/dca/cycle-list
- [x] GET /api/v5/tradingBot/dca/position-details

<!-- Trading Bot — DCA: 13/13 implemented -->

## Copy Trading

- [x] GET /api/v5/copytrading/current-subpositions
- [x] GET /api/v5/copytrading/subpositions-history
- [x] POST /api/v5/copytrading/algo-order
- [x] POST /api/v5/copytrading/close-subposition
- [x] GET /api/v5/copytrading/instruments
- [x] POST /api/v5/copytrading/set-instruments
- [x] GET /api/v5/copytrading/profit-sharing-details
- [x] GET /api/v5/copytrading/total-profit-sharing
- [x] GET /api/v5/copytrading/unrealized-profit-sharing-details
- [x] POST /api/v5/copytrading/stop-copy-trading
- [x] GET /api/v5/copytrading/current-lead-traders
- [x] GET /api/v5/copytrading/public-lead-traders
- [x] GET /api/v5/copytrading/public-stats
- [x] GET /api/v5/copytrading/public-preference-currency
- [x] GET /api/v5/copytrading/public-current-subpositions
- [x] GET /api/v5/copytrading/public-subpositions-history
- [x] GET /api/v5/copytrading/config
- [x] GET /api/v5/copytrading/copy-settings
- [x] GET /api/v5/copytrading/public-config
- [x] GET /api/v5/copytrading/public-copy-traders
- [x] GET /api/v5/copytrading/public-pnl
- [x] GET /api/v5/copytrading/public-weekly-pnl
- [x] GET /api/v5/copytrading/total-unrealized-profit-sharing
- [x] POST /api/v5/copytrading/amend-copy-settings
- [x] POST /api/v5/copytrading/amend-profit-sharing-ratio
- [x] POST /api/v5/copytrading/first-copy-settings

<!-- Copy Trading: 26/26 implemented -->
<!-- Excluded: batch-set-leverage and copytrade/create-sgl-link are absent from the current OKX V5 Global API guide. -->

## Affiliate

- [x] GET /api/v5/affiliate/performance/summary
- [x] GET /api/v5/affiliate/invitee/detail
- [x] GET /api/v5/affiliate/invitee/list
- [x] GET /api/v5/affiliate/link/list
- [x] GET /api/v5/affiliate/co-inviter/list
- [x] GET /api/v5/affiliate/sub-affiliate/list
- [x] GET /api/v5/affiliate/invitee/relation
- [x] GET /api/v5/affiliate/tvb/performance/summary
- [x] GET /api/v5/affiliate/tvb/tier-breakdown
- [x] GET /api/v5/affiliate/tvb/invitee/list
- [x] GET /api/v5/affiliate/tvb/invitee/detail
- [x] GET /api/v5/affiliate/tvb/invitee/relation
- [x] GET /api/v5/affiliate/tvb/link/list

<!-- Affiliate: 13/13 implemented -->
<!-- Excluded: users/partner/if-rebate is absent from the current OKX V5 Global API guide. -->

## Broker / Partner

<!-- Broker / Partner: 0/0 current documented endpoints -->
<!-- Excluded: both broker/fd/rebate-per-orders operations are absent from the current OKX V5 Global API guide. -->

## Status

- [x] GET /api/v5/system/status

<!-- Status: 1/1 implemented -->

## Announcement

- [x] GET /api/v5/support/announcements
- [x] GET /api/v5/support/announcement-types

<!-- Announcement: 2/2 implemented -->

## Post-2026-06-17 Catch-up & `api_coverage` Alignment

The sections above preserve the `2026-06-17` audit baseline (383/383). The items below record post-`2026-06-17` OKX additions/retirements implemented in `TASK-008` and explain how `TODO.md` relates to `tests/api_coverage.rs`.

### Additional REST endpoints implemented (+20, total 403)

- **Account (+3)**
  - [x] POST /api/v5/account/activate-feature (`2026-09-30`, call only when order placement returns `54109`; `51773` unsupported)
  - [x] GET /api/v5/account/auto-earn-info (`2026-11-24`)
  - [x] GET /api/v5/account/liquidity-booster-budget (`2026-11-26`)
- **Copy Trading (+1)**
  - [x] POST /api/v5/copytrade/create-sgl-link (`2026-05-14` Signal Clone; uses `/api/v5/copytrade/*` prefix)
- **Funding Account (+2)**
  - [x] GET /api/v5/asset/travel-rule/get-locked (`2026-11-19`)
  - [x] POST /api/v5/asset/travel-rule/unlock (`2026-11-19`)
- **GLP / GLP-C (+11, `src/api/glp/`)**
  - [x] GET /api/v5/users/glp/todayperformance (`2026-07-23`, OKX Deprecated)
  - [x] GET /api/v5/users/glp/historicalperformance (`2026-07-23`, OKX Deprecated)
  - [x] GET /api/v5/users/glp/v2/overview (`2026-09-29`)
  - [x] GET /api/v5/users/glp/v2/details (`2026-09-29`)
  - [x] GET /api/v5/users/glp/v2/history/performance (`2026-09-29`)
  - [x] GET /api/v5/users/glp-c/instruments (`2026-11-26`, Beta)
  - [x] POST /api/v5/users/glp-c/enroll-instruments (`2026-11-26`, Beta)
  - [x] GET /api/v5/users/glp-c/enroll/stats (`2026-11-26`, Beta)
  - [x] GET /api/v5/users/glp-c/quote-assessment/minute (`2026-11-26`, Beta)
  - [x] GET /api/v5/users/glp-c/quote-assessment/hour/instrument (`2026-11-26`, Beta)
  - [x] GET /api/v5/users/glp-c/quote-assessment/hour/summary (`2026-11-26`, Beta)
- **Market Data (+1)**
  - [x] GET /api/v5/market/books-rpi (`2026-07-28` / `2026-11-05`, supersedes retired `books-elp`)
- **Public Data (+2)**
  - [x] GET /api/v5/public/delta-hedge-currencies (`2026-08-26`)
  - [x] GET /api/v5/public/corporate-actions (`2026-11-12`)

### Affiliate `2026-12-07` catch-up (+7, total 410)

- **Affiliate CPS/TVB (+7)**
  - [x] GET /api/v5/affiliate/invitee/relation (`2026-12-07`)
  - [x] GET /api/v5/affiliate/tvb/performance/summary
  - [x] GET /api/v5/affiliate/tvb/tier-breakdown
  - [x] GET /api/v5/affiliate/tvb/invitee/list
  - [x] GET /api/v5/affiliate/tvb/invitee/detail
  - [x] GET /api/v5/affiliate/tvb/invitee/relation (`2026-12-07`)
  - [x] GET /api/v5/affiliate/tvb/link/list
  - CPS invitee list: `keyword` parameter removed by OKX (requests containing it are rejected) and dropped from `InviteeListRequest` (breaking); `limit` maximum `100` -> `1000`; `affiliateCode` is now the attributed channel name (falls back to channel ID, `""` when none); unknown query parameters are rejected and `begin`/`end` must be paired on the CPS/TVB data-query endpoints.

### Non-endpoint protocol & model changes

- **WebSocket `:8443` removed**: WS URLs default to port `443` (`wss://{host}/ws/v5/{group}`).
- **WebSocket RPI channels (+2)**: `books-rpi` and `bbo-rpi-tbt` (`RpiBookLevel` / `RpiOrderBookUpdate`).
- **ELP → RPI migration (`2026-11-05`)**: `OrderType::Elp` replaced by `OrderType::Rpi`; `PlaceOrderRequest`/`AmendOrderRequest` add `rpiTakerAccess`/`rpiPxRound`; `FeeGroup::elp_maker` deprecated in favor of `rpi_maker`; `Instrument` adds `rpi_min_level`/`rpi_min_px_band`.
- **Crypto-USD → Crypto-USDC migration (`2026-09-30`)**: `Instrument::trade_quote_ccy_list` and `PlaceOrderRequest::trade_quote_ccy`.
- **Security Fund rework (`2026-12-01`)**: `GET /api/v5/public/insurance-fund` (`InsuranceFund` / `InsuranceFundDetail`) restructured to `{total, instFamily, instType, details[...]}` (30-day window).
- **Affiliate field completion (`2026-08-03`)**: `InviteeListRequest` adds `uid`, `join_time_begin`, `join_time_end`; `InviteeDetailRequest` / `InviteeDetail` add `period_type` / `vol_period`.
- **SBE binary WebSocket roadmap (`trade-sbe` / `private-sbe`)**: Deferred to a separate milestone (XML schema codegen, binary frame codecs, HTTP Upgrade auth, and the 500 connections / 5 min / IP rate limit). REST and JSON WebSocket are unaffected.

### `TODO.md` vs `tests/api_coverage.rs` scope alignment

- **`TODO.md`** tracks callable REST method implementation across the full SDK (383 baseline + 20 post-`2026-06-17` + 7 Affiliate `2026-12-07` = **410 implemented REST endpoints**).
- **`tests/api_coverage.rs`** is an integration-test coverage audit over a narrower **14-module subset** (`ENDPOINT_SOURCES`: `account`, `affiliate`, `copy_trading`, `finance`, `fiat`, `funding`, `glp`, `market`, `public_data`, `status`, `support`, `trade`, `trading_data`, `convert`; excluding `sub_account`, `rfq`, `spread`, `trading_bot`). Its `IMPLEMENTED_ENDPOINTS` registry currently holds **238** entries, which includes all 20 post-`2026-06-17` endpoints above and the 7 Affiliate `2026-12-07` endpoints.
- **Pre-existing `tests/api_coverage.rs` failures** (present before `TASK-008`, intentionally left untouched):
  1. `endpoint_path_registry_matches_current_source` reports 59 older endpoint paths present in `account`, `asset`, `fiat`, `finance`, `market`, `public`, and `rubik` `endpoints.rs` that are not registered in `IMPLEMENTED_ENDPOINTS`.
  2. `every_rest_endpoint_has_live_demo_or_todo_status` and `todo_statuses_explain_why_the_case_is_not_live` panic at `tests/trading_data.rs:20` because `// STATUS: implemented — ...` is not one of `LIVE`, `DEMO`, or `TODO`.
- **Per-file `TODO` annotations**: Implemented endpoints that lack live integration-test fixtures (for example `GET /api/v5/market/books-rpi` in `tests/market/todo.rs`, `tests/glp_todo.rs`, `tests/affiliate_todo.rs`, `tests/copy_trading_todo.rs`, `tests/account/todo.rs`) remain marked `// STATUS: TODO — ...` in `tests/` to track missing live assertions, not missing Rust methods.
