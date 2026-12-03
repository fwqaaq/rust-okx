use crate::model::TradeMode;
use crate::test_util::MockTransport;

use super::super::{
    AutoEarnInfoRequest, BalanceRequest, InterestAccruedRequest, InterestLimitsRequest,
    MaxLoanRequest, SetAutoEarnRequest, SetAutoLoanRequest, SetAutoRepayRequest,
    SpotBorrowRepayHistoryRequest, SpotManualBorrowRepayRequest,
};
use super::signed_client;

#[tokio::test]
async fn get_max_loan_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[{"instId":"BTC-USDT","mgnMode":"isolated","mgnCcy":"","maxLoan":"0.1","ccy":"BTC","side":"sell"},{"instId":"BTC-USDT","mgnMode":"isolated","mgnCcy":"USDT","maxLoan":"0.2","ccy":"USDT","side":"buy"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = MaxLoanRequest::new("BTC-USDT", TradeMode::Cross).margin_currency("USDT");

    let result = client.account().get_max_loan(&request).await.unwrap();
    assert_eq!(result[0].max_loan.as_str(), "0.1");

    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("instId=BTC-USDT&mgnMode=cross&mgnCcy=USDT")
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn get_interest_accrued_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[{
        "instId":"BTC-USDT","ccy":"BTC","mgnMode":"cross","type":"1",
        "interest":"0.0001","interestRate":"0.00001667","liab":"0.006","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = InterestAccruedRequest::new()
        .inst_id("BTC-USDT")
        .currency("BTC")
        .limit(1);

    let result = client
        .account()
        .get_interest_accrued(&request)
        .await
        .unwrap();
    assert_eq!(result[0].interest_rate.as_str(), "0.00001667");

    let req = mock.captured();
    assert_eq!(req.query(), Some("instId=BTC-USDT&ccy=BTC&limit=1"));
    assert!(req.is_signed());
}

#[tokio::test]
async fn get_interest_rate_queries_currency() {
    let body = r#"{"code":"0","msg":"","data":[{"ccy":"BTC","interestRate":"0.00007"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let result = client
        .account()
        .get_interest_rate(BalanceRequest::new().currency("BTC"))
        .await
        .unwrap();
    assert_eq!(result[0].ccy, "BTC");
    assert_eq!(result[0].interest_rate.as_str(), "0.00007");

    let req = mock.captured();
    assert_eq!(req.query(), Some("ccy=BTC"));
    assert!(req.is_signed());
}

#[tokio::test]
async fn get_interest_limits_uses_builder_query() {
    let body = r#"{"code":"0","msg":"","data":[{
        "debt":"0.5","interest":"0.001","loanAlloc":"","nextDiscountTime":"1729490400000","nextInterestTime":"1729490400000",
        "records":[{"ccy":"BTC","rate":"0.00007","loanQuota":"10","usedLoan":"0.01","interest":"0.001","surplusLmt":"9.99","surplusLmtDetails":{"allAcctRemainingQuota":"9.99","curAcctRemainingQuota":"9.99","platRemainingQuota":"9.99"}}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = InterestLimitsRequest::new().limit_type("1").currency("BTC");

    let result = client
        .account()
        .get_interest_limits(&request)
        .await
        .unwrap();
    assert_eq!(result[0].debt.as_str(), "0.5");
    assert_eq!(result[0].records[0].loan_quota.as_str(), "10");

    let req = mock.captured();
    assert_eq!(req.query(), Some("type=1&ccy=BTC"));
    assert!(req.is_signed());
}

#[tokio::test]
async fn spot_manual_borrow_repay_sends_signed_request() {
    let body = r#"{"code":"0","msg":"","data":[{
        "ccy":"BTC","side":"borrow","amt":"0.01","ordId":"","accBorrowed":"","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = SpotManualBorrowRepayRequest::new("BTC", "borrow", "0.01");

    let rows = client
        .account()
        .spot_manual_borrow_repay(&request)
        .await
        .unwrap();
    assert_eq!(rows[0].ccy, "BTC");
    assert_eq!(rows[0].side, "borrow");

    let req = mock.captured();
    assert_eq!(req.method, http::Method::POST);
    assert!(req.is_signed());
    let sent: serde_json::Value = serde_json::from_str(req.body_str()).unwrap();
    assert_eq!(sent["ccy"], "BTC");
    assert_eq!(sent["side"], "borrow");
    assert_eq!(sent["amt"], "0.01");
}

#[tokio::test]
async fn set_auto_repay_posts_body() {
    let body = r#"{"code":"0","msg":"","data":[{"autoRepay":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = SetAutoRepayRequest::new(true);

    client.account().set_auto_repay(&request).await.unwrap();

    let req = mock.captured();
    assert!(req.is_signed());
    assert!(req.body_str().contains(r#""autoRepay":true"#));
}

#[tokio::test]
async fn get_spot_borrow_repay_history_sends_signed_request() {
    let body = r#"{"code":"0","msg":"","data":[{
        "ccy":"BTC","type":"borrow","amt":"0.01","accBorrowed":"0.02",
        "refundAmt":"0","penaltyAmt":"0","ts":"1597026383085"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = SpotBorrowRepayHistoryRequest::new().currency("BTC");

    client
        .account()
        .get_spot_borrow_repay_history(&request)
        .await
        .unwrap();

    let req = mock.captured();
    assert!(req.is_signed());
    assert_eq!(req.query(), Some("ccy=BTC"));
}

#[tokio::test]
async fn set_auto_loan_posts_body() {
    let body = r#"{"code":"0","msg":"","data":[{"autoLoan":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let result = client
        .account()
        .set_auto_loan(&SetAutoLoanRequest::new(true))
        .await
        .unwrap();
    assert!(result[0].auto_loan);

    let req = mock.captured();
    assert_eq!(req.method, http::Method::POST);
    assert!(req.uri.ends_with("/api/v5/account/set-auto-loan"));
    let sent: serde_json::Value = serde_json::from_str(req.body_str()).unwrap();
    assert_eq!(sent["autoLoan"], true);
    assert!(req.is_signed());
}

#[tokio::test]
async fn set_auto_earn_posts_body() {
    let body = r#"{"code":"0","msg":"","data":[{}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = SetAutoEarnRequest::new("0", "BTC", "turn_on");

    client.account().set_auto_earn(&request).await.unwrap();

    let req = mock.captured();
    assert!(req.is_signed());
    let sent: serde_json::Value = serde_json::from_str(req.body_str()).unwrap();
    assert_eq!(sent["earnType"], "0");
    assert_eq!(sent["ccy"], "BTC");
    assert_eq!(sent["action"], "turn_on");
}

#[tokio::test]
async fn get_auto_earn_info_omits_default_query_and_parses_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"ccy":"USDT","earnType":"0","earnApr":"0.0227","earnQuota":"5000000"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .account()
        .get_auto_earn_info(&AutoEarnInfoRequest::new())
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ccy, "USDT");
    assert_eq!(rows[0].earn_type, "0");
    assert_eq!(rows[0].earn_apr.as_str(), "0.0227");
    assert_eq!(rows[0].earn_quota.as_str(), "5000000");

    let req = mock.captured();
    assert_eq!(req.method, http::Method::GET);
    assert!(req.uri.ends_with("/api/v5/account/auto-earn-info"));
    assert_eq!(req.query(), None);
    assert!(req.is_signed());
}

#[tokio::test]
async fn get_auto_earn_info_filters_and_handles_unlimited_or_empty() {
    let body = r#"{"code":"0","msg":"","data":[{"ccy":"BTC","earnType":"1","earnApr":"0.015","earnQuota":""}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = AutoEarnInfoRequest::new().currency("BTC").earn_type("1");

    let rows = client.account().get_auto_earn_info(&request).await.unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ccy, "BTC");
    assert_eq!(rows[0].earn_type, "1");
    assert_eq!(rows[0].earn_apr.as_str(), "0.015");
    assert!(rows[0].earn_quota.is_empty());

    let req = mock.captured();
    assert_eq!(req.method, http::Method::GET);
    assert!(
        req.uri
            .ends_with("/api/v5/account/auto-earn-info?ccy=BTC&earnType=1")
    );
    assert_eq!(req.query(), Some("ccy=BTC&earnType=1"));
    assert!(req.is_signed());

    let empty_mock = MockTransport::new(r#"{"code":"0","msg":"","data":[]}"#);
    let empty_client = signed_client(empty_mock.clone());
    let empty_rows = empty_client
        .account()
        .get_auto_earn_info(&request)
        .await
        .unwrap();
    assert!(empty_rows.is_empty());
    let empty_req = empty_mock.captured();
    assert!(empty_req.is_signed());
}
