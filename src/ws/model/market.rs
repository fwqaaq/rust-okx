//! Market data channel models (`tickers`, `candles`, `trades`, `books`, etc.).
//!
//! Public channels; no authentication required.

use serde::Deserialize;

use super::ExtraFields;
pub use crate::api::market::RpiBookLevel;
use crate::model::NumberString;

/// Access element `index` from a JSON array, falling back to `NumberString::default()`.
pub(super) fn array_value(values: &[NumberString], index: usize) -> NumberString {
    values.get(index).cloned().unwrap_or_default()
}

/// `tickers` channel row.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-tickers-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TickerUpdate {
    /// Instrument type, e.g., `SPOT`, `SWAP`, `FUTURES`, `OPTION`.
    #[serde(default)]
    pub inst_type: String,
    /// Instrument ID, e.g., `BTC-USDT`.
    #[serde(default)]
    pub inst_id: String,
    /// Last traded price.
    #[serde(default)]
    pub last: NumberString,
    /// Last traded size.
    #[serde(default)]
    pub last_sz: NumberString,
    /// Best ask price.
    #[serde(default)]
    pub ask_px: NumberString,
    /// Best ask size.
    #[serde(default)]
    pub ask_sz: NumberString,
    /// Best bid price.
    #[serde(default)]
    pub bid_px: NumberString,
    /// Best bid size.
    #[serde(default)]
    pub bid_sz: NumberString,
    /// Open price over the last 24 hours.
    #[serde(default)]
    pub open24h: NumberString,
    /// Highest price over the last 24 hours.
    #[serde(default)]
    pub high24h: NumberString,
    /// Lowest price over the last 24 hours.
    #[serde(default)]
    pub low24h: NumberString,
    /// Trading volume in quote currency over the last 24 hours.
    #[serde(default)]
    pub vol_ccy24h: NumberString,
    /// Trading volume in base currency (or contracts for derivatives) over the last 24 hours.
    #[serde(default)]
    pub vol24h: NumberString,
    /// Open price at the start of day (00:00 UTC).
    #[serde(default)]
    pub sod_utc0: NumberString,
    /// Open price at the start of day (08:00 UTC+8).
    #[serde(default)]
    pub sod_utc8: NumberString,
    /// Ticker push time (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// `candle*` channel row represented by OKX's nine-element array.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-candlesticks-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "Vec<NumberString>", rename_all = "camelCase")]
#[non_exhaustive]
pub struct CandleUpdate {
    /// Opening time of the candlestick (Unix milliseconds).
    pub ts: NumberString,
    /// Open price.
    pub o: NumberString,
    /// Highest price.
    pub h: NumberString,
    /// Lowest price.
    pub l: NumberString,
    /// Close price.
    pub c: NumberString,
    /// Trading volume in contracts (derivatives) or base currency (SPOT/MARGIN).
    pub vol: NumberString,
    /// Trading volume in base currency (derivatives) or quote currency (SPOT/MARGIN).
    pub vol_ccy: NumberString,
    /// Trading volume in quote currency, e.g., `USDT` for `BTC-USDT` and `BTC-USDT-SWAP`,
    /// `USD` for `BTC-USD-SWAP`.
    pub vol_ccy_quote: NumberString,
    /// Candlestick state: `0` incomplete (still forming), `1` completed.
    pub confirm: NumberString,
}

impl From<Vec<NumberString>> for CandleUpdate {
    fn from(values: Vec<NumberString>) -> Self {
        Self {
            ts: array_value(&values, 0),
            o: array_value(&values, 1),
            h: array_value(&values, 2),
            l: array_value(&values, 3),
            c: array_value(&values, 4),
            vol: array_value(&values, 5),
            vol_ccy: array_value(&values, 6),
            vol_ccy_quote: array_value(&values, 7),
            confirm: array_value(&values, 8),
        }
    }
}

/// `trades` channel row.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-trades-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TradeUpdate {
    /// Instrument ID, e.g., `BTC-USDT`.
    #[serde(default)]
    pub inst_id: String,
    /// Trade ID assigned by OKX.
    #[serde(default)]
    pub trade_id: String,
    /// Trade price.
    #[serde(default)]
    pub px: NumberString,
    /// Trade size.
    #[serde(default)]
    pub sz: NumberString,
    /// Trade side: `buy` or `sell`.
    #[serde(default)]
    pub side: String,
    /// Trade source.
    ///
    /// Empty string for regular trades. `"1"` indicates a block trade.
    #[serde(default)]
    pub source: String,
    /// Number of trades aggregated into this push (only applicable to the `trades` channel).
    #[serde(default)]
    pub count: NumberString,
    /// Trade timestamp (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// `trades-all` channel row.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-all-trades-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AllTradeUpdate {
    /// Instrument ID, e.g., `BTC-USDT`.
    #[serde(default)]
    pub inst_id: String,
    /// Trade ID assigned by OKX.
    #[serde(default)]
    pub trade_id: String,
    /// Trade price.
    #[serde(default)]
    pub px: NumberString,
    /// Trade size.
    ///
    /// For spot, the unit is base currency; for FUTURES/SWAP/OPTION, the unit is contract.
    #[serde(default)]
    pub sz: NumberString,
    /// Trade side: `buy` or `sell`.
    #[serde(default)]
    pub side: String,
    /// Order source: `"0"` = normal, `"1"` = Enhanced Liquidity Program order.
    #[serde(default)]
    pub source: String,
    /// Trade timestamp (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// `option-trades` channel row.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-option-trades-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionTradeUpdate {
    /// Instrument ID, e.g., `BTC-USD-240329-40000-C`.
    #[serde(default)]
    pub inst_id: String,
    /// Instrument family, e.g., `BTC-USD`.
    #[serde(default)]
    pub inst_family: String,
    /// Trade ID assigned by OKX.
    #[serde(default)]
    pub trade_id: String,
    /// Trade price.
    #[serde(default)]
    pub px: NumberString,
    /// Trade size (number of contracts).
    #[serde(default)]
    pub sz: NumberString,
    /// Trade side: `buy` or `sell`.
    #[serde(default)]
    pub side: String,
    /// Option type: `C` (call) or `P` (put).
    #[serde(default)]
    pub opt_type: String,
    /// Implied volatility at the fill price.
    #[serde(default)]
    pub fill_vol: NumberString,
    /// Forward price at the time of the trade.
    #[serde(default)]
    pub fwd_px: NumberString,
    /// Index price at the time of the trade.
    #[serde(default)]
    pub idx_px: NumberString,
    /// Mark price at the time of the trade.
    #[serde(default)]
    pub mark_px: NumberString,
    /// Trade timestamp (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// `call-auction-details` channel row.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-call-auction-details-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CallAuctionDetailsUpdate {
    /// Instrument ID, e.g., `BTC-USDT`.
    #[serde(default)]
    pub inst_id: String,
    /// Equilibrium price — the price at which the maximum volume can be matched.
    #[serde(default)]
    pub eq_px: NumberString,
    /// Total matched volume at the equilibrium price.
    #[serde(default)]
    pub matched_sz: NumberString,
    /// Unmatched volume remaining at the equilibrium price.
    #[serde(default)]
    pub unmatched_sz: NumberString,
    /// Auction end time (Unix milliseconds).
    #[serde(default)]
    pub auction_end_time: NumberString,
    /// Auction state.
    ///
    /// Documented values: `prepareStart`, `parallelTrading`, `callAuction`,
    /// `cancelOrder`, `matchWaiting`, `matched`, `normal`.
    #[serde(default)]
    pub state: String,
    /// Push time (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// An order book push from `books`, `books5`, or tick-by-tick book channels.
///
/// For `books-rpi` and `bbo-rpi-tbt`, use [`RpiOrderBookUpdate`] / [`RpiBookLevel`],
/// because the third element in an RPI level is `nonRpiQty` rather than `liquidated_order_count`.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-order-book-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OrderBookUpdate {
    /// Ask levels sorted from best (lowest) price to worst.
    #[serde(default)]
    pub asks: Vec<BookLevel>,
    /// Bid levels sorted from best (highest) price to worst.
    #[serde(default)]
    pub bids: Vec<BookLevel>,
    /// CRC32 checksum of the top-25 bid/ask levels for integrity verification.
    #[serde(default)]
    pub checksum: i64,
    /// Sequence ID of the previous message; used to detect gaps.
    ///
    /// Only applicable to `books`, `books-l2-tbt`, and `books50-l2-tbt`.
    #[serde(default)]
    pub prev_seq_id: i64,
    /// Sequence ID of the current message; monotonically increasing.
    #[serde(default)]
    pub seq_id: i64,
    /// Order book generation time (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// An RPI order book push from `books-rpi` or `bbo-rpi-tbt`.
///
/// Each level is a [`RpiBookLevel`] `[price, totalQty, nonRpiQty, count]`.
/// `bbo-rpi-tbt` sends a 1-level snapshot and updates on change (~10ms) built solely
/// from RPI orders (including hidden ones), returning `[]` for `asks` or `bids` when
/// no RPI liquidity exists on that side.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-books-rpi-channel>
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct RpiOrderBookUpdate {
    /// Ask levels sorted from best (lowest) price to worst (`[]` when no RPI orders on `bbo-rpi-tbt`).
    #[serde(default)]
    pub asks: Vec<RpiBookLevel>,
    /// Bid levels sorted from best (highest) price to worst (`[]` when no RPI orders on `bbo-rpi-tbt`).
    #[serde(default)]
    pub bids: Vec<RpiBookLevel>,
    /// Sequence ID of the previous message (`-1` on initial `books-rpi` snapshot; omitted/`0` on `bbo-rpi-tbt`).
    #[serde(default)]
    pub prev_seq_id: i64,
    /// Sequence ID of the current message; monotonically increasing.
    #[serde(default)]
    pub seq_id: i64,
    /// Order book generation time (Unix milliseconds).
    #[serde(default)]
    pub ts: NumberString,
    /// Unrecognized fields retained for forward compatibility.
    #[serde(flatten, default)]
    pub extra: ExtraFields,
}

/// A single four-value WebSocket order-book level (non-RPI channels).
///
/// RPI channels (`books-rpi`, `bbo-rpi-tbt`) use [`RpiBookLevel`] instead because
/// their third element is `nonRpiQty` rather than `liquidated_order_count`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "Vec<NumberString>", rename_all = "camelCase")]
#[non_exhaustive]
pub struct BookLevel {
    /// The limit price of this order book level.
    pub price: NumberString,

    /// The total depth or size available at this price level (in coins or contracts).
    pub size: NumberString,

    /// The number of liquidation orders currently resting at this price level.
    pub liquidated_order_count: NumberString,

    /// The total number of individual orders making up the total size at this level.
    pub order_count: NumberString,
}

impl From<Vec<NumberString>> for BookLevel {
    fn from(values: Vec<NumberString>) -> Self {
        Self {
            price: array_value(&values, 0),
            size: array_value(&values, 1),
            liquidated_order_count: array_value(&values, 2),
            order_count: array_value(&values, 3),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ticker_and_retains_new_fields() {
        let row: TickerUpdate = serde_json::from_str(
            r#"{"instType":"SPOT","instId":"BTC-USDT","last":"1","ts":"2","futureField":"ok"}"#,
        )
        .unwrap();
        assert_eq!(row.inst_id, "BTC-USDT");
        assert_eq!(row.extra["futureField"], "ok");
    }

    #[test]
    fn parses_market_candle_array() {
        let row: CandleUpdate =
            serde_json::from_str(r#"["1","2","3","4","5","6","7","8","1"]"#).unwrap();
        assert_eq!(row.ts.as_str(), "1");
        assert_eq!(row.vol.as_str(), "6");
        assert_eq!(row.confirm.as_str(), "1");
    }

    #[test]
    fn parses_all_trade_update() {
        let row: AllTradeUpdate = serde_json::from_str(
            r#"{"instId":"BTC-USDT","tradeId":"130639474","px":"42219.9","sz":"0.12060306","side":"buy","source":"0","ts":"1630048897897"}"#,
        )
        .unwrap();
        assert_eq!(row.inst_id, "BTC-USDT");
        assert_eq!(row.trade_id, "130639474");
        assert_eq!(row.source, "0");
        assert_eq!(row.ts.as_str(), "1630048897897");
    }

    #[test]
    fn parses_option_trade_update() {
        let row: OptionTradeUpdate = serde_json::from_str(
            r#"{"fillVol":"0.5066007836914062","fwdPx":"16469.69928595038","idxPx":"16537.2","instFamily":"BTC-USD","instId":"BTC-USD-230224-18000-C","markPx":"0.04690107010619562","optType":"C","px":"0.045","side":"sell","sz":"2","tradeId":"38","ts":"1672286551080"}"#,
        )
        .unwrap();
        assert_eq!(row.inst_id, "BTC-USD-230224-18000-C");
        assert_eq!(row.inst_family, "BTC-USD");
        assert_eq!(row.opt_type, "C");
        assert_eq!(row.fill_vol.as_str(), "0.5066007836914062");
    }

    #[test]
    fn parses_rpi_order_book_update_and_empty_asks() {
        let row: RpiOrderBookUpdate = serde_json::from_str(
            r#"{"asks":[],"bids":[["67854.8","1.7","1.2","3"]],"ts":"1785310731002","prevSeqId":332042172451,"seqId":332042172452,"futureField":"ok"}"#,
        )
        .unwrap();
        assert!(row.asks.is_empty());
        assert_eq!(row.bids.len(), 1);
        assert_eq!(row.bids[0].price.as_str(), "67854.8");
        assert_eq!(row.bids[0].total_qty.as_str(), "1.7");
        assert_eq!(row.bids[0].non_rpi_qty.as_str(), "1.2");
        assert_eq!(row.bids[0].count.as_str(), "3");
        assert_eq!(row.ts.as_str(), "1785310731002");
        assert_eq!(row.prev_seq_id, 332042172451);
        assert_eq!(row.seq_id, 332042172452);
        assert_eq!(row.extra["futureField"], "ok");
    }
}
