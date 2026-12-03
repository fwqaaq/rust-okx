use crate::common::public_client;
use rust_okx::api::public_data::{
    CorporateActionsRequest, DeltaHedgeCurrenciesRequest, InstIdRequest, InstrumentsRequest,
    UnderlyingRequest,
};
use rust_okx::model::InstType;

#[tokio::test]
async fn public_instruments_and_time_parse() {
    let client = public_client();

    // API: GET /api/v5/public/instruments
    // STATUS: LIVE — public, read-only.
    let instruments = client
        .public_data()
        .get_instruments(&InstrumentsRequest::new(InstType::Spot))
        .await
        .expect("public/instruments");
    assert!(instruments.iter().any(|row| row.inst_id == "BTC-USDT"));

    // API: GET /api/v5/public/time
    // STATUS: LIVE — public, read-only.
    let rows = client
        .public_data()
        .get_system_time()
        .await
        .expect("public/time");
    assert!(!rows.is_empty());
}

#[tokio::test]
async fn public_derivatives_reference_data_parse() {
    let client = public_client();

    // API: GET /api/v5/public/funding-rate
    // STATUS: LIVE — public, read-only.
    client
        .public_data()
        .get_funding_rate(&InstIdRequest::new("BTC-USDT-SWAP"))
        .await
        .expect("public/funding-rate");

    // API: GET /api/v5/public/price-limit
    // STATUS: LIVE — public, read-only.
    client
        .public_data()
        .get_price_limit(&InstIdRequest::new("BTC-USDT-SWAP"))
        .await
        .expect("public/price-limit");

    // API: GET /api/v5/public/underlying
    // STATUS: LIVE — public, read-only.
    client
        .public_data()
        .get_underlying(&UnderlyingRequest::new("OPTION"))
        .await
        .expect("public/underlying");

    // API: GET /api/v5/public/delta-hedge-currencies
    // STATUS: LIVE — public, read-only.
    let all_mappings = client
        .public_data()
        .get_delta_hedge_currencies(&DeltaHedgeCurrenciesRequest::new())
        .await
        .expect("public/delta-hedge-currencies");
    assert!(all_mappings.iter().any(|row| !row.ccy.is_empty()));

    let eth_mappings = client
        .public_data()
        .get_delta_hedge_currencies(&DeltaHedgeCurrenciesRequest::new().ccy("ETH"))
        .await
        .expect("public/delta-hedge-currencies?ccy=ETH");
    assert!(eth_mappings.iter().any(|row| row.ccy == "ETH"));

    // API: GET /api/v5/public/corporate-actions
    // STATUS: LIVE — public, read-only.
    let ca = client
        .public_data()
        .get_corporate_actions(&CorporateActionsRequest::new().limit("5"))
        .await
        .expect("public/corporate-actions");
    assert!(ca.events.iter().all(|row| !row.ca_event_id.is_empty()));

    // OKX enforces a 1 req / 2s IP rate limit on /api/v5/public/corporate-actions.
    tokio::time::sleep(std::time::Duration::from_secs(3)).await;

    let ca_aapl = client
        .public_data()
        .get_corporate_actions(&CorporateActionsRequest::new().ticker("AAPL").limit("5"))
        .await
        .expect("public/corporate-actions?ticker=AAPL");
    assert!(
        ca_aapl
            .events
            .iter()
            .all(|row| row.underlying == "AAPL" && !row.ca_event_id.is_empty())
    );
}
