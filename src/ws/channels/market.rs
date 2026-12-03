//! `market` WebSocket channel helpers.

use crate::ws::Arg;

/// Subscribe to `tickers` for one instrument.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-tickers-channel>
pub fn tickers(inst_id: impl Into<String>) -> Arg {
    Arg::new("tickers").inst_id(inst_id)
}

/// Subscribe to a `candle*` channel such as `candle1m`.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-candlesticks-channel>
pub fn candlesticks(channel: impl Into<String>, inst_id: impl Into<String>) -> Arg {
    Arg::new(channel).inst_id(inst_id)
}

/// Subscribe to aggregated `trades`.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-trades-channel>
pub fn trades(inst_id: impl Into<String>) -> Arg {
    Arg::new("trades").inst_id(inst_id)
}

/// Subscribe to `trades-all`.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-all-trades-channel>
pub fn all_trades(inst_id: impl Into<String>) -> Arg {
    Arg::new("trades-all").inst_id(inst_id)
}

/// Subscribe to an order-book channel such as `books`, `books5`, `bbo-tbt`, `books50-l2-tbt`, `books-l2-tbt`.
///
/// For RPI order-book channels (`books-rpi` and `bbo-rpi-tbt`), prefer
/// [`books_rpi`] and [`bbo_rpi_tbt`], whose pushes deserialize as
/// [`crate::ws::model::RpiOrderBookUpdate`] / [`crate::ws::model::RpiBookLevel`].
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-order-book-channel>
pub fn order_book(channel: impl Into<String>, inst_id: impl Into<String>) -> Arg {
    Arg::new(channel).inst_id(inst_id)
}

/// Subscribe to the consolidated `books-rpi` order-book channel for one instrument.
///
/// Merges organic depth with tradeable RPI liquidity using four-value levels
/// `[price, totalQty, nonRpiQty, count]` (`prevSeqId`/`seqId` sequencing, no checksum).
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-books-rpi-channel>
pub fn books_rpi(inst_id: impl Into<String>) -> Arg {
    Arg::new("books-rpi").inst_id(inst_id)
}

/// Subscribe to the tick-by-tick `bbo-rpi-tbt` top-of-book RPI channel for one instrument.
///
/// Sends an initial 1-level snapshot followed by updates on change (~10ms). Built solely
/// from RPI orders (including hidden ones); `asks` or `bids` is `[]` when no RPI order
/// is resting on that side.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-bbo-rpi-tbt-channel>
pub fn bbo_rpi_tbt(inst_id: impl Into<String>) -> Arg {
    Arg::new("bbo-rpi-tbt").inst_id(inst_id)
}

/// Subscribe to `option-trades` for one instrument family.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-option-trades-channel>
pub fn option_trades(
    inst_type: impl Into<String>,
    inst_id: Option<impl Into<String>>,
    inst_family: Option<impl Into<String>>,
) -> Arg {
    let mut arg = Arg::new("option-trades").inst_type(inst_type);
    if let Some(inst_id) = inst_id {
        arg = arg.inst_id(inst_id);
    }
    if let Some(inst_family) = inst_family {
        arg = arg.inst_family(inst_family)
    }
    arg
}

/// Subscribe to `call-auction-details` for one instrument.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-market-data-ws-call-auction-details-channel>
pub fn call_auction_details(inst_id: impl Into<String>) -> Arg {
    Arg::new("call-auction-details").inst_id(inst_id)
}
