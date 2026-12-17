use super::{
    InviteeDetailRequest, InviteeListRequest, InviteeRelationRequest, PerformanceSummaryRequest,
    TvbInviteeDetailRequest, TvbInviteeListRequest, TvbLinkListRequest,
    TvbPerformanceSummaryRequest, TvbTierBreakdownRequest,
};
use crate::test_util::MockTransport;
use crate::{Credentials, OkxClient};

fn signed_client(mock: MockTransport) -> OkxClient<MockTransport> {
    OkxClient::with_transport(mock)
        .credentials(Credentials::new("key", "secret", "pass"))
        .build()
}

#[tokio::test]
async fn performance_summary_preserves_official_precision() {
    let body = r#"{"code":"0","msg":"","data":[{"uTime":"1777541513000","inviteeCnt":"102","depAmt":"1756.287846940199989393","details":[{"commissionCategory":"SPOT","firstTraderCnt":"17","traderCnt":"17","vol":"21548.6417826825604","commission":"3.322319946747010328"}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_performance_summary(&PerformanceSummaryRequest {
            period_type: Some("total".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(rows[0].dep_amt.as_str(), "1756.287846940199989393");
    assert_eq!(
        rows[0].details[0].commission.as_str(),
        "3.322319946747010328"
    );
    assert_eq!(mock.captured().query(), Some("periodType=total"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn invitee_detail_matches_official_example() {
    let body = r#"{"msg":"","code":"0","data":[{"accFee":"0","affiliateCode":"HIIIIII","depAmt":"0","wdAmt":"0","firstTradeTime":"","inviteeLevel":"2","inviteeRebateRate":"0.39","joinTime":"1712546713000","kycTime":"","level":"Lv1","region":"Vietnam","totalCommission":"0","volMonth":"0","totalVol":"0"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_invitee_detail(&InviteeDetailRequest {
            uid: "11111111".into(),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(rows[0].affiliate_code, "HIIIIII");
    assert_eq!(rows[0].invitee_rebate_rate.as_str(), "0.39");
    assert!(rows[0].vol_period.is_empty());
    assert_eq!(mock.captured().query(), Some("uid=11111111"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn invitee_detail_with_period_type_serializes_query_and_parses_vol_period() {
    let body = r#"{"msg":"","code":"0","data":[{"accFee":"0","affiliateCode":"HIIIIII","depAmt":"0","wdAmt":"0","firstTradeTime":"","inviteeLevel":"2","inviteeRebateRate":"0.39","joinTime":"1712546713000","kycTime":"","level":"Lv1","region":"Vietnam","totalCommission":"0","volMonth":"0","totalVol":"0","volPeriod":"1234.56"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = InviteeDetailRequest::new("11111111").period_type("last_30d");

    let rows = client
        .affiliate()
        .get_invitee_detail(&request)
        .await
        .unwrap();

    assert_eq!(rows[0].vol_period.as_str(), "1234.56");
    assert_eq!(
        mock.captured().query(),
        Some("uid=11111111&periodType=last_30d")
    );
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn invitee_list_retains_total_page_metadata() {
    let body = r#"{"code":"0","msg":"","totalPage":"5","data":[{"uid":"835449167911924693","country":"CN","joinTime":"1777448564000","firstTradeTime":"","channelName":"X2UWA2T89","rebateRate":"0.1600","feeTierRank":"0","kycStatus":"verified","kycTime":"1777448563000","depAmt":"0.0000000000","totalVol":"0.0000000000","totalFee":"0.0000000000","totalCommission":"0.0000000000","isCompliant":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = InviteeListRequest {
        page: Some("1".into()),
        kyc_status: Some("verified".into()),
        ..Default::default()
    };

    let page = client.affiliate().get_invitees(&request).await.unwrap();

    assert_eq!(page.total_page.as_str(), "5");
    assert_eq!(page.data[0].uid, "835449167911924693");
    assert_eq!(mock.captured().query(), Some("page=1&kycStatus=verified"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn invitee_list_serializes_uid_and_join_time_filters() {
    let body = r#"{"code":"0","msg":"","totalPage":"5","data":[{"uid":"835449167911924693","country":"CN","joinTime":"1777448564000","firstTradeTime":"","channelName":"X2UWA2T89","rebateRate":"0.1600","feeTierRank":"0","kycStatus":"verified","kycTime":"1777448563000","depAmt":"0.0000000000","totalVol":"0.0000000000","totalFee":"0.0000000000","totalCommission":"0.0000000000","isCompliant":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = InviteeListRequest {
        uid: Some("835449167911924693,835449167911924700".into()),
        join_time_begin: Some("1777000000000".into()),
        join_time_end: Some("1777500000000".into()),
        ..Default::default()
    };

    let page = client.affiliate().get_invitees(&request).await.unwrap();

    assert_eq!(page.data[0].uid, "835449167911924693");
    assert_eq!(
        mock.captured().query(),
        Some(
            "uid=835449167911924693%2C835449167911924700&joinTimeBegin=1777000000000&joinTimeEnd=1777500000000"
        )
    );
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn invitee_relation_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"isInvitedByMe":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_invitee_relation(&InviteeRelationRequest::new("855082962927686909"))
        .await
        .unwrap();

    assert!(rows[0].is_invited_by_me);
    assert_eq!(mock.captured().query(), Some("uid=855082962927686909"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn tvb_performance_summary_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"tradingVolBonus":"15.60","validVol":"125000.00","eligibleVol":"98400.00","validInviteeCnt":"102","validTraderCnt":"26","eligibleTraderCnt":"19","validDepAmt":"1420.113200000000000000","validFirstTraderCnt":"17","validFirstDepositorCnt":"12","multiplier":"0.5","ccy":"USDC","uTime":"1777541513000"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_tvb_performance_summary(&TvbPerformanceSummaryRequest {
            period_type: Some("last_30d".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(rows[0].trading_vol_bonus.as_str(), "15.60");
    assert_eq!(rows[0].valid_dep_amt.as_str(), "1420.113200000000000000");
    assert_eq!(rows[0].multiplier.as_str(), "0.5");
    assert_eq!(rows[0].ccy, "USDC");
    assert_eq!(mock.captured().query(), Some("periodType=last_30d"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn tvb_tier_breakdown_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"multiplier":"0.5","tradingVolBonus":"15.5875","ccy":"USDC","uTime":"1784505600000","tiers":[{"level":"Regular User","validVol":"82000","eligibleVol":"60000","bonusRate":"0.00035","tradingVolBonus":"10.5"},{"level":"VIP 1","validVol":"21500","eligibleVol":"20000","bonusRate":"0.000305","tradingVolBonus":"3.05"},{"level":"VIP 2","validVol":"10000","eligibleVol":"10000","bonusRate":"0.000255","tradingVolBonus":"1.275"},{"level":"VIP 3","validVol":"6100","eligibleVol":"5000","bonusRate":"0.00019","tradingVolBonus":"0.475"},{"level":"VIP 4","validVol":"2400","eligibleVol":"2400","bonusRate":"0.000175","tradingVolBonus":"0.21"},{"level":"VIP 5","validVol":"1300","eligibleVol":"1000","bonusRate":"0.000155","tradingVolBonus":"0.0775"}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_tvb_tier_breakdown(&TvbTierBreakdownRequest {
            period_type: Some("last_30d".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(rows[0].trading_vol_bonus.as_str(), "15.5875");
    assert_eq!(rows[0].tiers.len(), 6);
    assert_eq!(rows[0].tiers[0].level, "Regular User");
    assert_eq!(rows[0].tiers[0].bonus_rate.as_str(), "0.00035");
    assert_eq!(rows[0].tiers[5].level, "VIP 5");
    assert_eq!(mock.captured().query(), Some("periodType=last_30d"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn tvb_invitee_list_matches_official_example_and_serializes_filters() {
    let body = r#"{"code":"0","msg":"","totalPage":"1","data":[{"tradingVolBonus":"18.75","validVol":"60700.00","eligibleVol":"47400.00","validDepAmt":"2246.56","validInviteeCnt":"3","validFirstTraderCnt":"1","validTraderCnt":"2","eligibleTraderCnt":"1","invitees":[{"uid":"855082962927686909","joinTime":"1782129625000","country":"NL","kycTime":"1782129625324","affiliateCode":"54022003","firstTradeTime":"1782216025000","level":"Regular User","validVol":"12500.00","eligibleVol":"9800.00","validDepAmt":"106.56","note":"VIP client from IG","kycStatus":"verified","inviteeSiteDC":"2","firstDepositTime":"1782302425000","wdAmt":"","assetRangeLower":"","assetRangeUpper":"","feeTierLevel":"0","channelNote":"Instagram campaign"},{"uid":"855082962927686910","joinTime":"1781784025000","country":"DE","kycTime":"1781870425000","affiliateCode":"54022003","firstTradeTime":"1781956825000","level":"VIP 1","validVol":"48200.00","eligibleVol":"37600.00","validDepAmt":"2140.00","note":"","kycStatus":"verified","inviteeSiteDC":"2","firstDepositTime":"1781956825000","wdAmt":"","assetRangeLower":"","assetRangeUpper":"","feeTierLevel":"10","channelNote":""},{"uid":"855082962927686911","joinTime":"1781525625000","country":"FR","kycTime":"","affiliateCode":"54022003","firstTradeTime":"","level":"Regular User","validVol":"0","eligibleVol":"0","validDepAmt":"0","note":"","kycStatus":"unverified","inviteeSiteDC":"2","firstDepositTime":"","wdAmt":"","assetRangeLower":"","assetRangeUpper":"","feeTierLevel":"0","channelNote":""}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());
    let request = TvbInviteeListRequest {
        period_type: Some("last_30d".into()),
        fee_tier: Some(vec!["0".into(), "10".into()]),
        trade_type: Some("ALL".into()),
        uids: Some("855082962927686909,855082962927686910".into()),
        invitee_site_dc: Some("2".into()),
        order_by: Some("validVol".into()),
        order_dir: Some("desc".into()),
        page: Some("1".into()),
        limit: Some("100".into()),
        ..Default::default()
    };

    let page = client.affiliate().get_tvb_invitees(&request).await.unwrap();

    assert_eq!(page.total_page.as_str(), "1");
    assert_eq!(page.data[0].trading_vol_bonus.as_str(), "18.75");
    assert_eq!(page.data[0].valid_invitee_cnt.as_str(), "3");
    assert_eq!(page.data[0].invitees.len(), 3);
    assert_eq!(page.data[0].invitees[0].uid, "855082962927686909");
    assert_eq!(page.data[0].invitees[0].invitee_site_dc, "2");
    assert_eq!(page.data[0].invitees[0].fee_tier_level, "0");
    assert!(page.data[0].invitees[0].wd_amt.is_empty());
    assert!(page.data[0].invitees[2].first_trade_time.is_empty());
    assert_eq!(
        mock.captured().query(),
        Some(
            "periodType=last_30d&feeTier=0%2C10&tradeType=ALL&uids=855082962927686909%2C855082962927686910&inviteeSiteDC=2&orderBy=validVol&orderDir=desc&page=1&limit=100"
        )
    );
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn tvb_invitee_detail_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"uid":"855082962927686909","inviterUid":"853364004059009741","joinTime":"1782129625000","country":"NL","kycStatus":"verified","kycTime":"1782129625324","affiliateCode":"54022003","note":"VIP client from IG","firstTradeTime":"","level":"Regular User","validVol":"12500.00","eligibleVol":"9800.00","validDepAmt":"1420.11","inviteeSiteDC":"2","firstDepositTime":"1782302425000","wdAmt":"","assetRangeLower":"","assetRangeUpper":"","feeTierLevel":"0","channelNote":"Instagram campaign"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_tvb_invitee_detail(&TvbInviteeDetailRequest::new("855082962927686909"))
        .await
        .unwrap();

    assert_eq!(rows[0].inviter_uid, "853364004059009741");
    assert_eq!(rows[0].level, "Regular User");
    assert_eq!(rows[0].valid_dep_amt.as_str(), "1420.11");
    assert!(rows[0].first_trade_time.is_empty());
    assert!(rows[0].wd_amt.is_empty());
    assert_eq!(mock.captured().query(), Some("uid=855082962927686909"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn tvb_invitee_relation_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"isInvitedByMe":true}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .affiliate()
        .get_tvb_invitee_relation(&InviteeRelationRequest::new("855082962927686909"))
        .await
        .unwrap();

    assert!(rows[0].is_invited_by_me);
    assert_eq!(mock.captured().query(), Some("uid=855082962927686909"));
    assert!(mock.captured().is_signed());
}

#[tokio::test]
async fn tvb_link_list_matches_official_example() {
    let body = r#"{"code":"0","msg":"","totalPage":"3","data":[{"channelId":"245012001","channelName":"Summer Campaign","linkStatus":"normal","joinLink":"https://www.okx.com/join/245012001","note":"IG bio link","validInviteeCnt":"58","validTraderCnt":"24","eligibleTraderCnt":"21","validVol":"96500.00","eligibleVol":"84200.00","tradingVolBonus":"12.63","cTime":"1782129625000"},{"channelId":"245012002","channelName":"Telegram Group","linkStatus":"abnormal","joinLink":"https://www.okx.com/join/245012002","note":"","validInviteeCnt":"0","validTraderCnt":"0","eligibleTraderCnt":"0","validVol":"0","eligibleVol":"0","tradingVolBonus":"0","cTime":"1779537625000"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let page = client
        .affiliate()
        .get_tvb_links(&TvbLinkListRequest {
            link_type: Some("standard".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(page.total_page.as_str(), "3");
    assert_eq!(page.data[0].channel_name, "Summer Campaign");
    assert_eq!(page.data[0].trading_vol_bonus.as_str(), "12.63");
    assert_eq!(page.data[1].link_status, "abnormal");
    assert!(page.data[1].note.is_empty());
    assert_eq!(mock.captured().query(), Some("linkType=standard"));
    assert!(mock.captured().is_signed());
}
