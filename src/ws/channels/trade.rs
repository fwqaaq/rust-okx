//! `trade` WebSocket channel helpers.

use crate::ws::Arg;

/// Subscribe to `orders` for one instrument type.
///
/// No initial snapshot is pushed on subscribe; pushes are emitted only on new
/// orders or order updates.
///
/// # Push behavior (`2026-08-20`)
///
/// - For `post_only`, `mmp_and_post_only`, and `OrderType::Rpi` (including
///   deprecated `elp`) orders, failed placement (e.g., crossing the BBO or
///   failing RPI price verification) omits `state: "live"` and pushes only
///   `state: "canceled"`. Do not assume `live` always precedes `canceled`.
/// - On successful acceptance onto the order book, `state: "live"` is pushed
///   after book entry (~1 ms delay).
/// - When `rpiPxRound: true` adjusts an RPI maker price to satisfy the spacing
///   rule, the initial `live` push carries `amendSource: "6"` (`amendResult: "0"`).
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-order-channel>
pub fn orders(inst_type: impl Into<String>) -> Arg {
    Arg::new("orders").inst_type(inst_type)
}

/// Subscribe to `fills` for one instrument type.
///
/// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-fills-channel>
pub fn fills(inst_type: impl Into<String>) -> Arg {
    Arg::new("fills").inst_type(inst_type)
}
