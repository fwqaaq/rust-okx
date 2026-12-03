use http::Method;

use crate::error::RestError;
use crate::test_util::MockTransport;

use super::super::{TravelRuleQuestionnaire, UnlockTravelRuleDepositRequest};
use super::signed_client;

#[tokio::test]
async fn get_locked_travel_rule_deposits_matches_official_response_example() {
    let body = r#"{"code":"0","msg":"","data":[{
        "depId":"98765",
        "txId":"0xabc123def456789",
        "addr":"0xdef456abc789012",
        "ccy":"USDT",
        "chain":"ERC20",
        "amt":"100.00000000",
        "ts":"1714564800000"
    }]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .funding()
        .get_locked_travel_rule_deposits()
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].dep_id, "98765");
    assert_eq!(rows[0].tx_id, "0xabc123def456789");
    assert_eq!(rows[0].addr, "0xdef456abc789012");
    assert_eq!(rows[0].ccy, "USDT");
    assert_eq!(rows[0].chain, "ERC20");
    assert_eq!(rows[0].amt.as_str(), "100.00000000");
    assert_eq!(rows[0].ts.as_str(), "1714564800000");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.ends_with("/api/v5/asset/travel-rule/get-locked"));
    assert_eq!(req.query(), None);
    assert!(req.is_signed());
}

#[tokio::test]
async fn get_locked_travel_rule_deposits_handles_empty_list() {
    let body = r#"{"code":"0","msg":"","data":[]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .funding()
        .get_locked_travel_rule_deposits()
        .await
        .unwrap();
    assert!(rows.is_empty());

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.is_signed());
}

#[tokio::test]
async fn unlock_travel_rule_deposit_matches_official_examples() {
    let body = r#"{"code":"0","msg":"","data":[{"result":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let questionnaire = TravelRuleQuestionnaire::new("2", "exchange")
        .exch_id("0")
        .exch_name("Example Exchange")
        .orig_first_name("Alex")
        .orig_last_name("Chen")
        .orig_country("SG")
        .orig_geo_address("123 Main St, Singapore 018956")
        .orig_dob("1990-01-01")
        .orig_pob("SG");
    let request = UnlockTravelRuleDepositRequest::new("1234567890", questionnaire);
    let rows = client
        .funding()
        .unlock_travel_rule_deposit(&request)
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].result);

    let req = mock.captured();
    assert_eq!(req.method, Method::POST);
    assert!(req.uri.ends_with("/api/v5/asset/travel-rule/unlock"));
    assert!(req.is_signed());

    let sent: serde_json::Value = serde_json::from_str(req.body_str()).unwrap();
    assert_eq!(sent["depId"], "1234567890");
    assert_eq!(sent["questionnaire"]["personType"], "2");
    assert_eq!(sent["questionnaire"]["walletType"], "exchange");
    assert_eq!(sent["questionnaire"]["exchId"], "0");
    assert_eq!(sent["questionnaire"]["exchName"], "Example Exchange");
    assert_eq!(sent["questionnaire"]["origFirstName"], "Alex");
    assert_eq!(sent["questionnaire"]["origLastName"], "Chen");
    assert_eq!(sent["questionnaire"]["origCountry"], "SG");
    assert_eq!(
        sent["questionnaire"]["origGeoAddress"],
        "123 Main St, Singapore 018956"
    );
    assert_eq!(sent["questionnaire"]["origDob"], "1990-01-01");
    assert_eq!(sent["questionnaire"]["origPob"], "SG");
    assert!(sent["questionnaire"].get("origCompanyName").is_none());
    assert!(sent["questionnaire"].get("origNationality").is_none());
    assert!(
        sent["questionnaire"]
            .get("brazilClassificationCode")
            .is_none()
    );
}

#[tokio::test]
async fn unlock_travel_rule_deposit_handles_empty_data_and_error_codes() {
    let mock = MockTransport::new(r#"{"code":"0","msg":"","data":[]}"#);
    let client = signed_client(mock.clone());
    let request = UnlockTravelRuleDepositRequest::new(
        "1234567890",
        TravelRuleQuestionnaire::new("1", "private")
            .orig_company_name("Acme Pte Ltd")
            .orig_country("SG")
            .orig_nationality("SG")
            .brazil_classification_code("1001"),
    );

    let rows = client
        .funding()
        .unlock_travel_rule_deposit(&request)
        .await
        .unwrap();
    assert!(rows.is_empty());
    let req = mock.captured();
    assert!(req.is_signed());

    let err_mock = MockTransport::new(
        r#"{"code":"58388","msg":"Control test required, please complete it in App/Web","data":[]}"#,
    );
    let err_client = signed_client(err_mock.clone());
    let err = err_client
        .funding()
        .unlock_travel_rule_deposit(&request)
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        crate::Error::Rest(RestError::Okx { ref code, .. }) if code == "58388"
    ));
    assert!(err_mock.captured().is_signed());
}
