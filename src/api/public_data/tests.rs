use crate::model::InstType;
use crate::test_util::MockTransport;
use crate::{Credentials, OkxClient};

use super::{CurrencyRequest, InstIdRequest, InstrumentsRequest};

#[tokio::test]
async fn get_instruments_builds_request_and_parses() {
    let body = r#"{"code":"0","msg":"","data":[{
        "alias":"","auctionEndTime":"","baseCcy":"BTC","category":"1",
        "ctMult":"","ctType":"","ctVal":"","ctValCcy":"",
        "contTdSwTime":"1704876947000","expTime":"","futureSettlement":false,
        "groupId":"1","instFamily":"","instId":"BTC-USDT","instType":"SPOT",
        "lever":"10","listTime":"1606468572000","lotSz":"0.00000001",
        "maxIcebergSz":"9999999999.0000000000000000","maxLmtAmt":"1000000",
        "maxLmtSz":"9999999999","maxMktAmt":"1000000","maxMktSz":"",
        "maxStopSz":"","maxTriggerSz":"9999999999.0000000000000000",
        "maxTwapSz":"9999999999.0000000000000000","minSz":"0.00001",
        "optType":"","openType":"call_auction","preMktSwTime":"",
        "quoteCcy":"USDT","tradeQuoteCcyList":["USDT"],"settleCcy":"",
        "state":"live","ruleType":"normal","stk":"","tickSz":"0.1","uly":"",
        "instIdCode":1000000000,"instCategory":"1",
        "upcChg":[{"param":"tickSz","newValue":"0.0001","effTime":"1704876947000"}]
    }]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let request = InstrumentsRequest::new(InstType::Spot);
    let instruments = client
        .public_data()
        .get_instruments(&request)
        .await
        .unwrap();

    assert_eq!(instruments.len(), 1);
    assert_eq!(instruments[0].inst_id, "BTC-USDT");
    assert_eq!(instruments[0].base_ccy, "BTC");
    assert_eq!(instruments[0].tick_sz.as_str(), "0.1");
    assert_eq!(instruments[0].trade_quote_ccy_list, vec!["USDT"]);
    assert!(instruments[0].rpi_min_level.is_empty());
    assert!(instruments[0].rpi_min_px_band.is_empty());

    let req = mock.captured();
    assert_eq!(req.method, http::Method::GET);
    assert!(
        req.uri
            .ends_with("/api/v5/public/instruments?instType=SPOT")
    );
    assert!(!req.is_signed(), "public endpoint must not be signed");
}

#[tokio::test]
async fn get_instruments_parses_rpi_and_trade_quote_ccy_fields() {
    let body = r#"{"code":"0","msg":"","data":[{
        "instType":"SPOT","instId":"BTC-USDT","baseCcy":"BTC","quoteCcy":"USDT",
        "lotSz":"0.00000001","tickSz":"0.1","minSz":"0.00001","state":"live",
        "rpiMinLevel":"4","rpiMinPxBand":"20","tradeQuoteCcyList":["USDT","USDC"]
    },{
        "instType":"SWAP","instId":"BTC-USDT-SWAP","uly":"BTC-USD","instFamily":"BTC-USD",
        "settleCcy":"USDT","lotSz":"1","tickSz":"0.1","minSz":"1","state":"live",
        "tradeQuoteCcyList":""
    }]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let instruments = client
        .public_data()
        .get_instruments(&InstrumentsRequest::new(InstType::Spot))
        .await
        .unwrap();

    assert_eq!(instruments.len(), 2);
    assert_eq!(instruments[0].rpi_min_level.as_str(), "4");
    assert_eq!(instruments[0].rpi_min_px_band.as_str(), "20");
    assert_eq!(instruments[0].trade_quote_ccy_list, vec!["USDT", "USDC"]);
    assert!(instruments[1].rpi_min_level.is_empty());
    assert!(instruments[1].rpi_min_px_band.is_empty());
    assert!(instruments[1].trade_quote_ccy_list.is_empty());

    let req = mock.captured();
    assert_eq!(req.method, http::Method::GET);
    assert!(
        req.uri
            .ends_with("/api/v5/public/instruments?instType=SPOT")
    );
    assert!(!req.is_signed(), "public endpoint must not be signed");
}

#[tokio::test]
async fn get_system_time_parses_time() {
    let body = r#"{"code":"0","msg":"","data":[{"ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let time = client.public_data().get_system_time().await.unwrap();
    assert_eq!(time[0].ts.as_str(), "1597026383085");

    let req = mock.captured();
    assert!(req.uri.ends_with("/api/v5/public/time"));
    assert_eq!(req.query(), None);
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_open_interest_uses_family_request() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"SWAP","instId":"BTC-USDT-SWAP","oi":"5000","oiCcy":"555.55","oiUsd":"50000","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::InstrumentFamilyRequest::new(InstType::Swap).inst_id("BTC-USDT-SWAP");

    let rows = client
        .public_data()
        .get_open_interest(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].oi.as_str(), "5000");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=SWAP&instId=BTC-USDT-SWAP"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_funding_rate_queries_instrument() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instId":"BTC-USDT-SWAP","fundingRate":"0.0001","nextFundingRate":"0.0002",
             "fundingTime":"1597026383085","nextFundingTime":"1597030000000"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let request = InstIdRequest::new("BTC-USDT-SWAP");
    let rows = client
        .public_data()
        .get_funding_rate(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].funding_rate.as_str(), "0.0001");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=BTC-USDT-SWAP"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_funding_rate_history_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[
            {"formulaType":"noRate","fundingRate":"0.0000746604960499",
             "fundingTime":"1703059200000","instId":"BTC-USD-SWAP","instType":"SWAP",
             "method":"next_period","realizedRate":"0.0000746572360545"},
            {"formulaType":"noRate","fundingRate":"0.000227985782722",
             "fundingTime":"1703030400000","instId":"BTC-USD-SWAP","instType":"SWAP",
             "method":"next_period","realizedRate":"0.0002279755647389"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::FundingRateHistoryRequest::new("BTC-USDT-SWAP")
        .before("10")
        .limit(1);

    let rows = client
        .public_data()
        .get_funding_rate_history(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].method, "next_period");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=BTC-USDT-SWAP&before=10&limit=1"));
    assert!(!req.query().unwrap().contains("after"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_price_limit_queries_instrument() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"SWAP","instId":"BTC-USDT-SWAP","buyLmt":"17057.9","sellLmt":"16388.9","ts":"1597026383085","enabled":true}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let request = InstIdRequest::new("BTC-USDT-SWAP");
    let rows = client
        .public_data()
        .get_price_limit(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].buy_lmt.as_str(), "17057.9");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=BTC-USDT-SWAP"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_mark_price_uses_family_request() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"SWAP","instId":"BTC-USDT-SWAP","markPx":"200","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::InstrumentFamilyRequest::new(InstType::Swap).inst_family("BTC-USDT");

    let rows = client.public_data().get_mark_price(&request).await.unwrap();
    assert_eq!(rows[0].mark_px.as_str(), "200");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=SWAP&instFamily=BTC-USDT"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_delivery_exercise_history_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"FUTURES","instId":"BTC-USD-240628","px":"42000","type":"delivery","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::DeliveryExerciseHistoryRequest::new(InstType::Futures)
        .underlying("BTC-USD")
        .limit(1);

    let rows = client
        .public_data()
        .get_delivery_exercise_history(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].exercise_type, "delivery");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=FUTURES&uly=BTC-USD&limit=1"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_position_tiers_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"SWAP","tdMode":"cross","instId":"BTC-USDT-SWAP","tier":"1",
             "minSz":"0","maxSz":"100","imr":"0.1","mmr":"0.05"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::PositionTiersRequest::new(InstType::Swap, "cross").tier("1");

    let rows = client
        .public_data()
        .get_position_tiers(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].tier, "1");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=SWAP&tdMode=cross&tier=1"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_underlying_queries_inst_type() {
    let body = r#"{"code":"0","msg":"","data":[["BTC-USD"]]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let rows = client
        .public_data()
        .get_underlying(&super::UnderlyingRequest::new("SWAP"))
        .await
        .unwrap();
    assert_eq!(rows[0], vec!["BTC-USD"]);

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=SWAP"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_insurance_fund_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[{
        "total":"1234567.89",
        "instFamily":"BTC-USDT",
        "instType":"SWAP",
        "details":[{
            "balance":"500000.00",
            "amt":"150.58",
            "ccy":"USDT",
            "type":"liquidation_balance_deposit",
            "ts":"1597026383085"
        }]
    }]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::InsuranceFundRequest::new(InstType::Swap)
        .fund_type("liquidation_balance_deposit")
        .inst_family("BTC-USDT")
        .currency("USDT");

    let rows = client
        .public_data()
        .get_insurance_fund(&request)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].total.as_str(), "1234567.89");
    assert_eq!(rows[0].inst_family, "BTC-USDT");
    assert_eq!(rows[0].inst_type, "SWAP");
    assert_eq!(rows[0].details.len(), 1);
    assert_eq!(rows[0].details[0].balance.as_str(), "500000.00");
    assert_eq!(rows[0].details[0].amt.as_str(), "150.58");
    assert_eq!(rows[0].details[0].ccy, "USDT");
    assert_eq!(rows[0].details[0].fund_type, "liquidation_balance_deposit");
    assert_eq!(rows[0].details[0].ts.as_str(), "1597026383085");

    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("instType=SWAP&type=liquidation_balance_deposit&ccy=USDT&instFamily=BTC-USDT")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_convert_contract_coin_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instId":"BTC-USDT-SWAP","sz":"1","px":"42000","unit":"coin"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::ConvertContractCoinRequest::new("1", "BTC-USDT-SWAP", "1")
        .price("42000")
        .unit("coin");

    let rows = client
        .public_data()
        .get_convert_contract_coin(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].unit, "coin");

    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("type=1&instId=BTC-USDT-SWAP&sz=1&px=42000&unit=coin")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_option_summary_uses_typed_query() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"OPTION","instFamily":"BTC-USD","instId":"BTC-USD-240628-50000-C","delta":"0.5","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::OptionSummaryRequest::new("BTC-USD");

    let rows = client
        .public_data()
        .get_option_summary(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].inst_family, "BTC-USD");
    let req = mock.captured();
    assert_eq!(req.query(), Some("instFamily=BTC-USD"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_estimated_price_queries_inst_id() {
    let body = r#"{"code":"0","msg":"","data":[
            {"instType":"FUTURES","instId":"BTC-USDT-201227","settlePx":"200","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let request = InstIdRequest::new("BTC-USD-240628");
    let rows = client
        .public_data()
        .get_estimated_price(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].settle_px.as_str(), "200");
    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=BTC-USD-240628"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_discount_rate_interest_free_quota_omits_currency() {
    let body = r#"{"code":"0","data":[{
        "amt":"0","ccy":"BTC","collateralRestrict":false,
        "details":[{"discountRate":"0.98","liqPenaltyRate":"0.02","maxAmt":"20","minAmt":"0","tier":"1","disCcyEq":"1000"},
                   {"discountRate":"0.9775","liqPenaltyRate":"0.0225","maxAmt":"25","minAmt":"20","tier":"2","disCcyEq":"2000"}],
        "discountLv":"1","minDiscountRate":"0"}],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let rows = client
        .public_data()
        .get_discount_rate_interest_free_quota(&CurrencyRequest::default())
        .await
        .unwrap();
    assert_eq!(rows[0].ccy, "BTC");
    assert_eq!(rows[0].amt.as_str(), "0");

    let req = mock.captured();
    assert_eq!(req.query(), None);
    assert!(!req.is_signed());
}

#[tokio::test]
async fn public_edge_requests_use_typed_queries() {
    let tick_body = r#"{"code":"0","msg":"","data":[
        {"instType":"OPTION","instFamily":"BTC-USD","tickBand":[{"minPx":"0","maxPx":"10","tickSz":"0.1"}],"ts":"1"}]}"#;
    let mock = MockTransport::new(tick_body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::InstrumentTickBandsRequest::new("OPTION");
    let rows = client
        .public_data()
        .get_instrument_tick_bands(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].inst_family, "BTC-USD");
    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=OPTION"));
    assert!(!req.is_signed());

    let trade_body = r#"{"code":"0","msg":"","data":[
        {"instId":"BTC-USD-240628-50000-C","tradeId":"1","px":"10","sz":"1","side":"buy","ts":"1"}]}"#;
    let mock = MockTransport::new(trade_body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::PublicOptionTradesRequest::new().inst_family("BTC-USD");
    client
        .public_data()
        .get_option_trades(&request)
        .await
        .unwrap();
    let req = mock.captured();
    assert_eq!(req.query(), Some("instFamily=BTC-USD"));
    assert!(!req.is_signed());

    let history_body = r#"{"code":"0","msg":"","data":[
        {"module":"1","instType":"SPOT","instId":"BTC-USDT","dateAggrType":"1D","value":"1","ts":"1"}]}"#;
    let mock = MockTransport::new(history_body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::MarketDataHistoryRequest::new()
        .module("1")
        .inst_type("SPOT")
        .inst_id_list("BTC-USDT")
        .date_aggregation("1D");
    client
        .public_data()
        .get_market_data_history(&request)
        .await
        .unwrap();
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("module=1&instType=SPOT&instIdList=BTC-USDT&dateAggrType=1D")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_mm_instrument_types_uses_typed_query() {
    let body = r#"{"code":"0","msg":"","data":[
        {"instId":"BTC-USDT-SWAP","instType":"SWAP","pairType":"A"},
        {"instId":"XAU-USDT-SWAP","instType":"SWAP","pairType":"B-TradFi"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::MmInstrumentTypesRequest::new().inst_type("SWAP");

    let rows = client
        .public_data()
        .get_mm_instrument_types(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].inst_id, "BTC-USDT-SWAP");
    assert_eq!(rows[1].pair_type, "B-TradFi");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=SWAP"));
    assert!(!req.is_signed(), "public endpoint must not be signed");
}

#[tokio::test]
async fn get_economic_calendar_signs_request_and_parses() {
    let body = r#"{"code":"0","msg":"","data":[
        {"actual":"7.8%","calendarId":"330631","category":"Harmonised Inflation Rate YoY",
         "ccy":"","date":"1700121600000","dateSpan":"0","event":"Harmonised Inflation Rate YoY",
         "forecast":"7.8%","importance":"1","prevInitial":"","previous":"9%",
         "refDate":"1698710400000","region":"Slovakia","uTime":"1700121605007","unit":"%"}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone())
        .credentials(Credentials::new("key", "secret", "pass"))
        .build();
    let request = super::EconomicCalendarRequest::new()
        .region("slovakia")
        .importance("1")
        .limit("100");

    let rows = client
        .public_data()
        .get_economic_calendar(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].calendar_id, "330631");
    assert_eq!(rows[0].previous, "9%");
    assert_eq!(rows[0].date.as_str(), "1700121600000");

    let req = mock.captured();
    assert_eq!(req.query(), Some("region=slovakia&importance=1&limit=100"));
    assert!(req.is_signed(), "economic-calendar requires authentication");
}

#[test]
fn public_quota_array_fields_accept_empty_string_or_null() {
    let discount: super::DiscountRateInterestFreeQuota =
        serde_json::from_str(r#"{"ccy":"USDT","amt":"0","discountLv":""}"#)
            .expect("discountLv should accept the empty-string wire representation");
    assert!(discount.discount_lv.is_empty());

    let quota: super::InterestRateLoanQuota = serde_json::from_str(
        r#"{
            "basic":"",
            "vip":null,
            "regular":[],
            "configCcyList":"",
            "config":[]
        }"#,
    )
    .expect("quota arrays should accept OKX empty wire representations");
    assert!(quota.basic.is_empty());
    assert!(quota.vip.is_empty());
    assert!(quota.regular.is_empty());
    assert!(quota.config_ccy_list.is_empty());
    assert!(quota.config.is_empty());

    let tick_band: super::InstrumentTickBand = serde_json::from_str(
        r#"{"instType":"OPTION","instFamily":"BTC-USD","tickBand":"","ts":"1"}"#,
    )
    .expect("tickBand should accept the empty-string wire representation");
    assert!(tick_band.tick_band.is_empty());
}

#[test]
fn array_or_empty_string_rejects_non_empty_strings() {
    let error = serde_json::from_str::<super::InstrumentTickBand>(
        r#"{"instType":"OPTION","instFamily":"BTC-USD","tickBand":"not-an-array","ts":"1"}"#,
    )
    .expect_err("a non-empty string must not silently decode as an empty array");

    assert!(
        error
            .to_string()
            .contains("expected an array or empty string")
    );
}

#[tokio::test]
async fn get_premium_history_uses_documented_query_and_response() {
    let body = r#"{"code":"0","data":[{
        "instId":"BTC-USDT-SWAP",
        "premium":"0.0000578896878167",
        "ts":"1713925924000"
    }],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::PremiumHistoryRequest::new("BTC-USDT-SWAP")
        .after("1713925924000")
        .limit("100");

    let rows = client
        .public_data()
        .get_premium_history(&request)
        .await
        .unwrap();

    assert_eq!(rows[0].premium.as_str(), "0.0000578896878167");
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("instId=BTC-USDT-SWAP&after=1713925924000&limit=100")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_event_contract_series_parses_nested_settlement() {
    let body = r#"{"code":"0","data":[{
        "seriesId":"BTC-ABOVE-DAILY",
        "freq":"daily",
        "title":"BTC price above 15k",
        "category":"Crypto",
        "settlement":{
            "method":"price_above",
            "closeEarly":false,
            "srcName":"okx_index",
            "underlying":"BTC-USDT"
        }
    }],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::EventContractSeriesRequest::new().series_id("BTC-ABOVE-DAILY");

    let rows = client
        .public_data()
        .get_event_contract_series(&request)
        .await
        .unwrap();

    assert_eq!(rows[0].settlement.method, "price_above");
    assert!(!rows[0].settlement.close_early);
    let req = mock.captured();
    assert_eq!(req.query(), Some("seriesId=BTC-ABOVE-DAILY"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_event_contract_events_accepts_documented_example() {
    let body = r#"{"code":"0","data":[{
        "seriesId":"BTC-ABOVE-DAILY",
        "eventId":"BTC-ABOVE-DAILY-260224-1600",
        "expTime":"1769697132335",
        "state":"live"
    }],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::EventContractEventsRequest::new("BTC-ABOVE-DAILY")
        .state("live")
        .limit("100");

    let rows = client
        .public_data()
        .get_event_contract_events(&request)
        .await
        .unwrap();

    assert_eq!(rows[0].event_id, "BTC-ABOVE-DAILY-260224-1600");
    assert!(rows[0].fix_time.is_empty());
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("seriesId=BTC-ABOVE-DAILY&state=live&limit=100")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_event_contract_markets_parses_all_documented_fields() {
    let body = r#"{"code":"0","data":[{
        "seriesId":"BTC-ABOVE-DAILY",
        "eventId":"BTC-ABOVE-DAILY-260224-1600",
        "instId":"BTC-ABOVE-DAILY-260224-1600-65000",
        "listTime":"1769697132335",
        "expTime":"1769697132335",
        "state":"live",
        "fixTime":"",
        "outcome":"0",
        "floorStrike":"120000",
        "capStrike":"",
        "settleValue":"",
        "disputed":false,
        "hitDir":""
    }],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::EventContractMarketsRequest::new("BTC-ABOVE-DAILY")
        .event_id("BTC-ABOVE-DAILY-260224-1600");

    let rows = client
        .public_data()
        .get_event_contract_markets(&request)
        .await
        .unwrap();

    assert_eq!(rows[0].floor_strike.as_str(), "120000");
    assert!(!rows[0].disputed);
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("seriesId=BTC-ABOVE-DAILY&eventId=BTC-ABOVE-DAILY-260224-1600")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_public_block_trades_parses_documented_fields() {
    let body = r#"{"code":"0","msg":"","data":[{
        "fillVol":"5",
        "fwdPx":"26857.86591585",
        "groupId":"",
        "idxPx":"26889.7",
        "instId":"BTC-USD-231013-22000-P",
        "markPx":"0.0000000000000001",
        "px":"0.0026",
        "side":"buy",
        "sz":"1",
        "tradeId":"632960608383700997",
        "ts":"1697181568974"
    }]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let rows = client
        .public_data()
        .get_public_block_trades(&InstIdRequest::new("BTC-USDT"))
        .await
        .unwrap();

    assert_eq!(rows[0].trade_id, "632960608383700997");
    assert_eq!(rows[0].fill_vol.as_str(), "5");
    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=BTC-USDT"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_estimated_settlement_info_parses_documented_fields() {
    let body = r#"{"code":"0","data":[{
        "estSettlePx":"2.5666068562369959",
        "instId":"XRP-USDT-250307",
        "nextSettleTime":"1741248000000",
        "ts":"1741246429748"
    }],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let rows = client
        .public_data()
        .get_estimated_settlement_info(&InstIdRequest::new("XRP-USDT-250307"))
        .await
        .unwrap();

    assert_eq!(rows[0].est_settle_px.as_str(), "2.5666068562369959");
    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=XRP-USDT-250307"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_settlement_history_parses_nested_details() {
    let body = r#"{"code":"0","data":[{
        "details":[{
            "instId":"XRP-USDT-250307",
            "settlePx":"2.5192078615298715"
        }],
        "ts":"1741161600000"
    }],"msg":""}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::SettlementHistoryRequest::new("XRP-USD").limit("100");

    let rows = client
        .public_data()
        .get_settlement_history(&request)
        .await
        .unwrap();

    assert_eq!(rows[0].details[0].inst_id, "XRP-USDT-250307");
    let req = mock.captured();
    assert_eq!(req.query(), Some("instFamily=XRP-USD&limit=100"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_insurance_fund_parses_rebalance_details_and_filters() {
    let body = r#"{"code":"0","msg":"","data":[{
        "total":"987654.32",
        "instFamily":"BTC-USD",
        "instType":"FUTURES",
        "details":[
            {
                "balance":"12.5",
                "amt":"-1.25",
                "ccy":"BTC",
                "type":"rebalance",
                "ts":"1764547200000"
            },
            {
                "balance":"13.75",
                "amt":"-0.5",
                "ccy":"BTC",
                "type":"bankruptcy_loss",
                "ts":"1764460800000"
            }
        ]
    }]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::InsuranceFundRequest::new(InstType::Futures)
        .fund_type("rebalance")
        .underlying("BTC-USD")
        .limit(10);

    let rows = client
        .public_data()
        .get_insurance_fund(&request)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].total.as_str(), "987654.32");
    assert_eq!(rows[0].inst_family, "BTC-USD");
    assert_eq!(rows[0].inst_type, "FUTURES");
    assert_eq!(rows[0].details.len(), 2);
    assert_eq!(rows[0].details[0].fund_type, "rebalance");
    assert_eq!(rows[0].details[0].amt.as_str(), "-1.25");
    assert_eq!(rows[0].details[0].balance.as_str(), "12.5");
    assert_eq!(rows[0].details[0].ccy, "BTC");
    assert_eq!(rows[0].details[0].ts.as_str(), "1764547200000");
    assert_eq!(rows[0].details[1].fund_type, "bankruptcy_loss");
    assert_eq!(rows[0].details[1].amt.as_str(), "-0.5");
    assert_eq!(rows[0].details[1].balance.as_str(), "13.75");
    assert_eq!(rows[0].details[1].ccy, "BTC");
    assert_eq!(rows[0].details[1].ts.as_str(), "1764460800000");

    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("instType=FUTURES&type=rebalance&uly=BTC-USD&limit=10")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_insurance_fund_handles_empty_details() {
    let body = r#"{"code":"0","msg":"","data":[{
        "total":"0",
        "instFamily":"ETH-USD",
        "instType":"OPTION",
        "details":[]
    }]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::InsuranceFundRequest::new(InstType::Option).inst_family("ETH-USD");

    let rows = client
        .public_data()
        .get_insurance_fund(&request)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].total.as_str(), "0");
    assert_eq!(rows[0].inst_family, "ETH-USD");
    assert_eq!(rows[0].inst_type, "OPTION");
    assert!(rows[0].details.is_empty());

    let req = mock.captured();
    assert_eq!(req.query(), Some("instType=OPTION&instFamily=ETH-USD"));
    assert!(!req.is_signed());
}

#[test]
fn insurance_fund_empty_string_or_omitted_details_deserializes_empty() {
    let empty_str: super::InsuranceFund = serde_json::from_str(
        r#"{"total":"100","instFamily":"BTC-USDT","instType":"SWAP","details":""}"#,
    )
    .expect("empty string details should deserialize as empty vec");
    assert!(empty_str.details.is_empty());

    let omitted: super::InsuranceFund =
        serde_json::from_str(r#"{"total":"100","instFamily":"BTC-USDT","instType":"SWAP"}"#)
            .expect("omitted details should deserialize as empty vec");
    assert!(omitted.details.is_empty());

    let null_details: super::InsuranceFund = serde_json::from_str(
        r#"{"total":"100","instFamily":"BTC-USDT","instType":"SWAP","details":null}"#,
    )
    .expect("null details should deserialize as empty vec");
    assert!(null_details.details.is_empty());
}

#[tokio::test]
async fn get_delta_hedge_currencies_full_mapping_omits_query() {
    let body = r#"{"code":"0","msg":"","data":[
        {"ccy":"ETH","hedgeCcy":["BETH"]},
        {"ccy":"XAU","hedgeCcy":["XAUT"]},
        {"ccy":"AAPL","hedgeCcy":["XAAPL"]}
    ]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();

    let rows = client
        .public_data()
        .get_delta_hedge_currencies(&super::DeltaHedgeCurrenciesRequest::new())
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].ccy, "ETH");
    assert_eq!(rows[0].hedge_ccy, vec!["BETH"]);
    assert_eq!(rows[1].ccy, "XAU");
    assert_eq!(rows[1].hedge_ccy, vec!["XAUT"]);
    assert_eq!(rows[2].ccy, "AAPL");
    assert_eq!(rows[2].hedge_ccy, vec!["XAAPL"]);

    let req = mock.captured();
    assert_eq!(req.query(), None);
    assert!(req.uri.ends_with("/api/v5/public/delta-hedge-currencies"));
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_delta_hedge_currencies_filters_by_ccy() {
    let body = r#"{"code":"0","msg":"","data":[{"ccy":"ETH","hedgeCcy":["BETH"]}]}"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::DeltaHedgeCurrenciesRequest::new().ccy("ETH");

    let rows = client
        .public_data()
        .get_delta_hedge_currencies(&request)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ccy, "ETH");
    assert_eq!(rows[0].hedge_ccy, vec!["BETH"]);

    let req = mock.captured();
    assert_eq!(req.query(), Some("ccy=ETH"));
    assert!(!req.is_signed());
}

#[test]
fn delta_hedge_currency_handles_empty_or_null_hedge_ccy() {
    let empty: super::DeltaHedgeCurrency =
        serde_json::from_str(r#"{"ccy":"ETH","hedgeCcy":""}"#).unwrap();
    assert!(empty.hedge_ccy.is_empty());

    let null: super::DeltaHedgeCurrency =
        serde_json::from_str(r#"{"ccy":"ETH","hedgeCcy":null}"#).unwrap();
    assert!(null.hedge_ccy.is_empty());
}

#[tokio::test]
async fn get_corporate_actions_parses_live_object_shape_and_queries() {
    let body = r#"{
        "code":"0",
        "data":{
            "dataStatus":"SUCCESS",
            "dataAsOf":"2026-12-03T04:30:04.969Z",
            "nextAfter":"djF8MTc5NjM0NjAwMDAwMHw2MmEwODNmYmIyOGVmODc1MzMxNDNkNDYxMjIyNWI5N3xlMTk5OTU1YWUxOTkyNzFm",
            "events":[
                {
                    "caEventId":"960ee26adcd1a7dd599543683a9346e4",
                    "eventVersion":2,
                    "underlying":"AAPL",
                    "bbGlobalId":"BBG000B9XRY4",
                    "exchange":"XNAS",
                    "actionType":"CASH_DIVIDEND",
                    "caClass":"DIVIDEND",
                    "dividendSize":"SMALL",
                    "cashDividend":{"cashDividend":"USD 0.27 / share"},
                    "status":"SCHEDULED",
                    "plannedCutoverAt":"2026-11-12T01:00:00Z",
                    "instruments":[
                        {"instId":"AAPL-USD_UM_XPERP-310613","state":"live"},
                        {"instId":"AAPL-USDT-SWAP","state":"live"}
                    ]
                }
            ]
        },
        "msg":""
    }"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::CorporateActionsRequest::new()
        .ticker("AAPL")
        .limit("2")
        .after("cursor1");

    let res = client
        .public_data()
        .get_corporate_actions(&request)
        .await
        .unwrap();
    assert_eq!(res.data_status, "SUCCESS");
    assert_eq!(res.data_as_of, "2026-12-03T04:30:04.969Z");
    assert_eq!(
        res.next_after.as_deref(),
        Some(
            "djF8MTc5NjM0NjAwMDAwMHw2MmEwODNmYmIyOGVmODc1MzMxNDNkNDYxMjIyNWI5N3xlMTk5OTU1YWUxOTkyNzFm"
        )
    );
    assert_eq!(res.events.len(), 1);
    let ev = &res.events[0];
    assert_eq!(ev.ca_event_id, "960ee26adcd1a7dd599543683a9346e4");
    assert_eq!(ev.event_version, 2);
    assert_eq!(ev.underlying, "AAPL");
    assert_eq!(ev.bb_global_id, "BBG000B9XRY4");
    assert_eq!(ev.exchange, "XNAS");
    assert_eq!(ev.action_type, "CASH_DIVIDEND");
    assert_eq!(ev.ca_class, "DIVIDEND");
    assert_eq!(ev.dividend_size, "SMALL");
    assert_eq!(
        ev.cash_dividend
            .as_ref()
            .expect("cashDividend")
            .cash_dividend,
        "USD 0.27 / share"
    );
    assert_eq!(ev.status, "SCHEDULED");
    assert_eq!(ev.planned_cutover_at, "2026-11-12T01:00:00Z");
    assert_eq!(ev.instruments.len(), 2);
    assert_eq!(ev.instruments[1].inst_id, "AAPL-USDT-SWAP");
    assert_eq!(ev.instruments[1].state, "live");

    let req = mock.captured();
    assert_eq!(req.query(), Some("ticker=AAPL&limit=2&after=cursor1"));
    assert!(
        req.uri
            .ends_with("/api/v5/public/corporate-actions?ticker=AAPL&limit=2&after=cursor1")
    );
    assert!(!req.is_signed());
}

#[tokio::test]
async fn get_corporate_actions_parses_docs_array_shape_and_split_fields() {
    let body = r#"{
        "code":"0",
        "msg":"",
        "data":[
            {
                "caEventId":"CA20261112AAPL001",
                "eventVersion":1,
                "underlying":"AAPL",
                "bbGlobalId":"BBG000B9XRY4",
                "exchange":"XNAS",
                "actionType":"CASH_DIVIDEND",
                "caClass":"DIVIDEND",
                "dividendSize":"MEDIUM",
                "cashDividend":{
                    "gross":"0.25",
                    "net":"0.2125",
                    "ccy":"USD",
                    "exDate":"1763164800000",
                    "recordDate":"1763251200000",
                    "paymentDate":"1763596800000"
                },
                "ratioFrom":"",
                "ratioTo":"",
                "status":"UPCOMING",
                "cutoverTime":"1762992000000",
                "instruments":[{"instId":"AAPL-USDT-SWAP","state":"live"}]
            },
            {
                "caEventId":"CA20261115NVDA002",
                "eventVersion":3,
                "underlying":"NVDA",
                "bbGlobalId":"BBG000BBJQM0",
                "exchange":"XNAS",
                "actionType":"STOCK_SPLIT",
                "caClass":"SPLIT",
                "dividendSize":"",
                "cashDividend":null,
                "ratioFrom":"1",
                "ratioTo":"10",
                "status":"COMPLETED",
                "cutoverTime":"1763300000000",
                "instruments":[{"instId":"NVDA-USDT-SWAP","state":"rebase"}]
            }
        ]
    }"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::CorporateActionsRequest::new()
        .inst_id("AAPL-USDT-SWAP")
        .before("CA999");

    let res = client
        .public_data()
        .get_corporate_actions(&request)
        .await
        .unwrap();
    assert!(res.data_status.is_empty());
    assert!(res.next_after.is_none());
    assert_eq!(res.events.len(), 2);

    let div = res.events[0].cash_dividend.as_ref().expect("cashDividend");
    assert_eq!(div.gross.as_str(), "0.25");
    assert_eq!(div.net.as_str(), "0.2125");
    assert_eq!(div.ccy, "USD");
    assert_eq!(div.ex_date.as_str(), "1763164800000");
    assert_eq!(div.record_date.as_str(), "1763251200000");
    assert_eq!(div.payment_date.as_str(), "1763596800000");
    assert_eq!(res.events[0].cutover_time.as_str(), "1762992000000");

    assert_eq!(res.events[1].action_type, "STOCK_SPLIT");
    assert!(res.events[1].cash_dividend.is_none());
    assert_eq!(res.events[1].ratio_from.as_str(), "1");
    assert_eq!(res.events[1].ratio_to.as_str(), "10");
    assert_eq!(res.events[1].instruments[0].state, "rebase");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=AAPL-USDT-SWAP&before=CA999"));
    assert!(!req.is_signed());
}

#[test]
fn corporate_actions_handles_empty_object_and_empty_array() {
    let empty_obj: super::CorporateActions = serde_json::from_str(
        r#"{"dataStatus":"SUCCESS","dataAsOf":"2026-12-03T04:31:08.596Z","nextAfter":null,"events":[]}"#,
    )
    .unwrap();
    assert_eq!(empty_obj.data_status, "SUCCESS");
    assert!(empty_obj.next_after.is_none());
    assert!(empty_obj.events.is_empty());

    let empty_arr: super::CorporateActions = serde_json::from_str("[]").unwrap();
    assert!(empty_arr.events.is_empty());
    assert!(empty_arr.next_after.is_none());
}

#[tokio::test]
async fn get_corporate_actions_parses_wrapped_live_array_shape_and_string_cash_dividend() {
    let body = r#"{
        "code":"0",
        "data":[
            {
                "dataStatus":"SUCCESS",
                "dataAsOf":"2026-12-03T08:08:59.002Z",
                "nextAfter":"djF8MTc5NjM0NjAwMDAwMHw2MmEwODNmYmIyOGVmODc1MzMxNDNkNDYxMjIyNWI5N3xlMTk5OTU1YWUxOTkyNzFm",
                "events":[
                    {
                        "caEventId":"960ee26adcd1a7dd599543683a9346e4",
                        "eventVersion":2,
                        "underlying":"AAPL",
                        "bbGlobalId":"BBG000B9XRY4",
                        "exchange":"XNAS",
                        "actionType":"CASH_DIVIDEND",
                        "caClass":"DIVIDEND",
                        "dividendSize":"SMALL",
                        "cashDividend":"USD 0.27 / share",
                        "status":"SCHEDULED",
                        "plannedCutoverAt":"2026-11-12T01:00:00Z",
                        "instruments":[
                            {"instId":"AAPL-USD_UM_XPERP-310613","state":"live"},
                            {"instId":"AAPL-USDT-SWAP","state":"live"}
                        ]
                    },
                    {
                        "caEventId":"67e7086bbe9f444cbbdc0d2f72b58976",
                        "eventVersion":1,
                        "underlying":"TESTA",
                        "bbGlobalId":"BBGANTXTESTA",
                        "exchange":"XNYS",
                        "actionType":"REVERSE_SPLIT",
                        "caClass":"SPLIT",
                        "ratioFrom":"8",
                        "ratioTo":"1",
                        "status":"SCHEDULED",
                        "plannedCutoverAt":"2026-12-03T08:45:00Z",
                        "instruments":[
                            {"instId":"TESTA-USDT-SWAP","state":"live"}
                        ]
                    },
                    {
                        "caEventId":"empty-cash-div-edge",
                        "eventVersion":1,
                        "underlying":"NVDA",
                        "actionType":"STOCK_SPLIT",
                        "caClass":"SPLIT",
                        "cashDividend":"",
                        "ratioFrom":"1",
                        "ratioTo":"10",
                        "status":"COMPLETED",
                        "instruments":[]
                    }
                ]
            }
        ],
        "msg":""
    }"#;
    let mock = MockTransport::new(body);
    let client = OkxClient::with_transport(mock.clone()).build();
    let request = super::CorporateActionsRequest::new()
        .ticker("AAPL")
        .limit("5");

    let res = client
        .public_data()
        .get_corporate_actions(&request)
        .await
        .unwrap();
    assert_eq!(res.data_status, "SUCCESS");
    assert_eq!(res.data_as_of, "2026-12-03T08:08:59.002Z");
    assert_eq!(
        res.next_after.as_deref(),
        Some(
            "djF8MTc5NjM0NjAwMDAwMHw2MmEwODNmYmIyOGVmODc1MzMxNDNkNDYxMjIyNWI5N3xlMTk5OTU1YWUxOTkyNzFm"
        )
    );
    assert_eq!(res.events.len(), 3);

    let div_event = &res.events[0];
    assert_eq!(div_event.ca_event_id, "960ee26adcd1a7dd599543683a9346e4");
    assert_eq!(div_event.underlying, "AAPL");
    let cash_div = div_event.cash_dividend.as_ref().expect("cashDividend");
    assert_eq!(cash_div.cash_dividend, "USD 0.27 / share");
    assert!(cash_div.gross.is_empty());
    assert_eq!(div_event.planned_cutover_at, "2026-11-12T01:00:00Z");
    assert_eq!(div_event.instruments.len(), 2);

    let split_event = &res.events[1];
    assert_eq!(split_event.ca_event_id, "67e7086bbe9f444cbbdc0d2f72b58976");
    assert_eq!(split_event.action_type, "REVERSE_SPLIT");
    assert!(split_event.cash_dividend.is_none());
    assert_eq!(split_event.ratio_from.as_str(), "8");
    assert_eq!(split_event.ratio_to.as_str(), "1");

    assert!(res.events[2].cash_dividend.is_none());

    let req = mock.captured();
    assert_eq!(req.query(), Some("ticker=AAPL&limit=5"));
    assert!(
        req.uri
            .ends_with("/api/v5/public/corporate-actions?ticker=AAPL&limit=5")
    );
    assert!(!req.is_signed());
}

#[test]
fn corporate_actions_handles_wrapped_empty_events_and_single_item_docs_array() {
    let wrapped_empty: super::CorporateActions = serde_json::from_str(
        r#"[{"dataStatus":"SUCCESS","dataAsOf":"2026-12-03T08:09:18.773Z","nextAfter":null,"events":[]}]"#,
    )
    .unwrap();
    assert_eq!(wrapped_empty.data_status, "SUCCESS");
    assert_eq!(wrapped_empty.data_as_of, "2026-12-03T08:09:18.773Z");
    assert!(wrapped_empty.next_after.is_none());
    assert!(wrapped_empty.events.is_empty());

    let wrapped_empty_str: super::CorporateActions = serde_json::from_str(
        r#"[{"dataStatus":"SUCCESS","dataAsOf":"2026-12-03T08:09:18.773Z","nextAfter":"","events":""}]"#,
    )
    .unwrap();
    assert_eq!(wrapped_empty_str.data_status, "SUCCESS");
    assert!(wrapped_empty_str.next_after.is_none());
    assert!(wrapped_empty_str.events.is_empty());

    let single_docs_item: super::CorporateActions = serde_json::from_str(
        r#"[{"caEventId":"CA20261112AAPL001","eventVersion":1,"underlying":"AAPL","actionType":"CASH_DIVIDEND","cashDividend":"USD 0.27 / share","instruments":[]}]"#,
    )
    .unwrap();
    assert!(single_docs_item.data_status.is_empty());
    assert!(single_docs_item.next_after.is_none());
    assert_eq!(single_docs_item.events.len(), 1);
    assert_eq!(single_docs_item.events[0].ca_event_id, "CA20261112AAPL001");
    assert_eq!(
        single_docs_item.events[0]
            .cash_dividend
            .as_ref()
            .expect("cashDividend")
            .cash_dividend,
        "USD 0.27 / share"
    );

    let malformed_wrapped: Result<super::CorporateActions, _> =
        serde_json::from_str(r#"[{"dataStatus":"SUCCESS","events":[{"eventVersion":"bad"}]}]"#);
    assert!(malformed_wrapped.is_err());
}
