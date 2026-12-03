//! Standard Trade WebSocket operations.

use crate::Error;
use crate::api::trade::{AmendOrderRequest, CancelOrderRequest, PlaceOrderRequest};
use crate::ws::client::OkxWs;
use crate::ws::conn::WsConnector;
use crate::ws::request::MassCancelRequest;

impl<C: WsConnector> OkxWs<C> {
    /// Send `order` to place one order over WebSocket.
    ///
    /// Reuses [`PlaceOrderRequest`], so OKX server-side rules — including
    /// `OrderType::Rpi` `54051` minimum notional thresholds (`SPOT` 500 /
    /// `FUTURES` 2000 / `SWAP` 5000 USD) and `2026-08-11` spacing/visibility
    /// rules (first visible opposite-side RPI only; hidden RPI excluded) — apply
    /// identically over WebSocket.
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-order>
    pub async fn place_order_ws(
        &mut self,
        id: impl Into<String>,
        request: &PlaceOrderRequest<'_>,
    ) -> Result<(), Error> {
        self.send_request(id, "order", std::slice::from_ref(request))
            .await
    }

    /// Send `batch-orders` to place multiple orders over WebSocket.
    ///
    /// Each item in `requests` is validated independently (including RPI `54051`
    /// minimum notional and spacing checks).
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-place-multiple-orders>
    pub async fn place_orders_ws(
        &mut self,
        id: impl Into<String>,
        requests: &[PlaceOrderRequest<'_>],
    ) -> Result<(), Error> {
        self.send_request(id, "batch-orders", requests).await
    }

    /// Send `cancel-order` to cancel one order over WebSocket.
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-cancel-order>
    pub async fn cancel_order_ws(
        &mut self,
        id: impl Into<String>,
        request: &CancelOrderRequest<'_>,
    ) -> Result<(), Error> {
        self.send_request(id, "cancel-order", std::slice::from_ref(request))
            .await
    }

    /// Send `batch-cancel-orders` to cancel multiple orders over WebSocket.
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-cancel-multiple-orders>
    pub async fn cancel_orders_ws(
        &mut self,
        id: impl Into<String>,
        requests: &[CancelOrderRequest<'_>],
    ) -> Result<(), Error> {
        self.send_request(id, "batch-cancel-orders", requests).await
    }

    /// Send `amend-order` to amend one order over WebSocket.
    ///
    /// For `OrderType::Rpi` orders, `54051` minimum notional checks re-run only
    /// when `newSz` is supplied, and spacing references only the first visible
    /// opposite-side RPI (hidden RPI excluded).
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-amend-order>
    pub async fn amend_order_ws(
        &mut self,
        id: impl Into<String>,
        request: &AmendOrderRequest<'_>,
    ) -> Result<(), Error> {
        self.send_request(id, "amend-order", std::slice::from_ref(request))
            .await
    }

    /// Send `batch-amend-orders` to amend multiple orders over WebSocket.
    ///
    /// Each amendment is validated independently (including RPI `54051` checks
    /// when `newSz` is supplied).
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-amend-multiple-orders>
    pub async fn amend_orders_ws(
        &mut self,
        id: impl Into<String>,
        requests: &[AmendOrderRequest<'_>],
    ) -> Result<(), Error> {
        self.send_request(id, "batch-amend-orders", requests).await
    }

    /// Send `mass-cancel` to cancel market-maker-protection orders.
    ///
    /// OKX docs: <https://www.okx.com/docs-v5/en/#order-book-trading-trade-ws-mass-cancel-order>
    pub async fn mass_cancel_ws(
        &mut self,
        id: impl Into<String>,
        request: &MassCancelRequest,
    ) -> Result<(), Error> {
        self.send_request_with_expiry(id, "mass-cancel", None, std::slice::from_ref(request))
            .await
    }
}
