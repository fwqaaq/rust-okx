use http::Method;

use super::{
    GlpCEligibleInstrumentsRequest, GlpCEnrollInstrumentsRequest, GlpCEnrollmentStatsRequest,
    GlpCHourlyAssessmentSummaryRequest, GlpCHourlyInstrumentAssessmentRequest, GlpCInstrumentSpec,
    GlpCMinuteAssessmentRequest, GlpHistoricalPerformanceRequest, GlpV2DetailsRequest,
    GlpV2PerformanceHistoryRequest,
};
use crate::test_util::MockTransport;
use crate::{Credentials, OkxClient};

fn signed_client(mock: MockTransport) -> OkxClient<MockTransport> {
    OkxClient::with_transport(mock)
        .credentials(Credentials::new("key", "secret", "pass"))
        .build()
}

#[tokio::test]
async fn glp_v2_overview_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"programs":[{"bizId":"16","program":"GLP_B","side":"MAKER","instrument":"PERP","currentTier":"Tier 2","estNextTier":"Tier 2","estNextStatus":"qualify","gracePeriodEndTime":"","requirement":[{"tier":"Tier 1","share":"0.005"},{"tier":"Tier 2","share":"0.003"}],"performance":[{"date":"1726531200000","assessPeriod":"PREVIOUS","share":"0.0035","vol":"140000"},{"date":"1726876800000","assessPeriod":"CURRENT","share":"0.004","vol":"200"}]}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client.glp().get_v2_overview().await.unwrap();

    assert_eq!(rows.len(), 1);
    let program = &rows[0].programs[0];
    assert_eq!(program.biz_id, "16");
    assert_eq!(program.program, "GLP_B");
    assert_eq!(program.side, "MAKER");
    assert_eq!(program.instrument, "PERP");
    assert_eq!(program.current_tier, "Tier 2");
    assert_eq!(program.est_next_status, "qualify");
    assert!(program.grace_period_end_time.is_empty());
    assert_eq!(
        program.requirement[0].share.as_ref().map(|s| s.as_str()),
        Some("0.005")
    );
    assert_eq!(program.performance[1].assess_period, "CURRENT");
    assert_eq!(
        program.performance[1].vol.as_ref().map(|s| s.as_str()),
        Some("200")
    );

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.ends_with("/api/v5/users/glp/v2/overview"));
    assert_eq!(req.query(), None);
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_v2_details_handles_nullable_metrics_and_query() {
    let body = r#"{"code":"0","msg":"","data":[{"assessStartTime":"1726790400000","assessEndTime":"1727308800000","performance":[{"date":"1726790400000","origVol":"100","origShare":"0.004","adjVol":"200","adjShare":"0.004","accOrigVol":"100","accOrigShare":"0.004","accAdjVol":"200","accAdjShare":"0.004"},{"date":"1726876800000","origVol":null,"origShare":null,"adjVol":"400","adjShare":"0.004","accOrigVol":"300","accOrigShare":"0.004","accAdjVol":"600","accAdjShare":"0.004"}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .glp()
        .get_v2_details(&GlpV2DetailsRequest::new("16"))
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].assess_start_time.as_str(), "1726790400000");
    assert_eq!(rows[0].assess_end_time.as_str(), "1727308800000");
    assert_eq!(
        rows[0].performance[0].orig_vol.as_ref().map(|s| s.as_str()),
        Some("100")
    );
    assert!(rows[0].performance[1].orig_vol.is_none());
    assert!(rows[0].performance[1].orig_share.is_none());
    assert_eq!(
        rows[0].performance[1].adj_vol.as_ref().map(|s| s.as_str()),
        Some("400")
    );

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.contains("/api/v5/users/glp/v2/details"));
    assert_eq!(req.query(), Some("bizId=16"));
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_v2_performance_history_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"performance":[{"assessStartTime":"1726185600000","assessEndTime":"1726704000000","tier":"Tier 3","nextTier":"Tier 2","accOrigVol":"100000","accOrigShare":"0.004","accAdjVol":"200000","accAdjShare":"0.004","assessResult":"upgrade"}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client
        .glp()
        .get_v2_performance_history(&GlpV2PerformanceHistoryRequest::new("16"))
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    let entry = &rows[0].performance[0];
    assert_eq!(entry.tier, "Tier 3");
    assert_eq!(entry.next_tier, "Tier 2");
    assert_eq!(entry.assess_result, "upgrade");
    assert_eq!(
        entry.acc_adj_vol.as_ref().map(|s| s.as_str()),
        Some("200000")
    );

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.contains("/api/v5/users/glp/v2/history/performance"));
    assert_eq!(req.query(), Some("bizId=16"));
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_today_performance_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"dataReady":true,"dataDate":"2026-07-13","account":{"masterAccountId":"83254548879789797","combinedAccountIds":["83254548879789798"]},"programs":[{"program":"SPOT","marketMakerBusinessId":"1","enrollmentStatus":"ENROLLED","marketMakerLevelId":"42","enrolledTierDisplay":"Tier 1 Class A","qualifyingPool":"TYPE_A","qualifyingRows":["TOTAL"],"daily":{"volume":{"typeA":{"maker":"1000000.00","taker":"1000000.00"},"typeBTotal":{"maker":"1000000.00","taker":"1000000.00"},"tradfiX2":{"maker":"1000000.00","taker":"1000000.00"},"total":{"maker":"2000000.00","taker":"2000000.00"}},"share":{"typeA":{"maker":"0.0000","taker":"0.0000"},"typeBAdj":{"maker":"0.0000","taker":"0.0000"},"total":{"maker":"0.0000","taker":"0.0000"}}},"mtd":{"volume":{"typeA":{"maker":"30000000.00","taker":"30000000.00"},"typeBTotal":{"maker":"30000000.00","taker":"30000000.00"},"tradfiX2":{"maker":"30000000.00","taker":"30000000.00"},"total":{"maker":"60000000.00","taker":"60000000.00"}},"share":{"typeA":{"maker":"0.0000","taker":"0.0000"},"typeBAdj":{"maker":"0.0000","taker":"0.0000"},"total":{"maker":"0.0000","taker":"0.0000"}},"mtdStatus":"QUALIFIED","qualifyingShare":{"maker":"0.0000","taker":"0.0000"}}}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let rows = client.glp().get_today_performance().await.unwrap();

    assert_eq!(rows.len(), 1);
    assert!(rows[0].data_ready);
    assert_eq!(rows[0].data_date, "2026-07-13");
    assert_eq!(rows[0].account.master_account_id, "83254548879789797");
    assert_eq!(
        rows[0].account.combined_account_ids,
        vec!["83254548879789798"]
    );
    let program = &rows[0].programs[0];
    assert_eq!(program.program, "SPOT");
    assert_eq!(program.market_maker_business_id, "1");
    assert_eq!(program.enrollment_status, "ENROLLED");
    assert_eq!(program.market_maker_level_id, "42");
    assert_eq!(program.enrolled_tier_display, "Tier 1 Class A");
    assert_eq!(program.qualifying_pool, "TYPE_A");
    assert_eq!(program.qualifying_rows, vec!["TOTAL"]);
    assert_eq!(
        program
            .daily
            .volume
            .tradfi_x2
            .as_ref()
            .unwrap()
            .maker
            .as_str(),
        "1000000.00"
    );
    assert_eq!(program.daily.volume.total.maker.as_str(), "2000000.00");
    assert_eq!(program.mtd.mtd_status, "QUALIFIED");
    assert_eq!(program.mtd.qualifying_share.taker.as_str(), "0.0000");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.ends_with("/api/v5/users/glp/todayperformance"));
    assert_eq!(req.query(), None);
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_historical_performance_matches_official_example_and_handles_fut_nto_nulls() {
    let body = r#"{"code":"0","msg":"","data":[{"date":"2026-07-13","volume":{"typeA":{"maker":"1000000.00","taker":"1000000.00"},"typeBTotal":{"maker":"1000000.00","taker":"1000000.00"},"tradfiX2":{"maker":"1000000.00","taker":"1000000.00"},"total":{"maker":"2000000.00","taker":"2000000.00"}},"share":{"typeA":{"maker":"0.0012","taker":"0.0010"},"typeBAdj":{"maker":"0.0012","taker":"0.0010"},"total":{"maker":"0.0012","taker":"0.0010"}}},{"date":"2026-07-12","volume":{"typeA":null,"typeBTotal":null,"tradfiX2":null,"total":{"maker":"1800000.00","taker":"1880000.00"}},"share":{"typeA":null,"typeBAdj":null,"total":{"maker":"0.0009","taker":"0.0008"}}}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request = GlpHistoricalPerformanceRequest::new("SPOT")
        .begin("1751299200000")
        .end("1753804800000")
        .limit(31);
    let rows = client
        .glp()
        .get_historical_performance(&request)
        .await
        .unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].date, "2026-07-13");
    assert_eq!(
        rows[0].volume.type_b_total.as_ref().unwrap().maker.as_str(),
        "1000000.00"
    );
    assert_eq!(
        rows[0].share.type_b_adj.as_ref().unwrap().taker.as_str(),
        "0.0010"
    );
    assert_eq!(rows[1].date, "2026-07-12");
    assert!(rows[1].volume.type_a.is_none());
    assert!(rows[1].volume.type_b_total.is_none());
    assert!(rows[1].volume.tradfi_x2.is_none());
    assert!(rows[1].share.type_a.is_none());
    assert!(rows[1].share.type_b_adj.is_none());
    assert_eq!(rows[1].volume.total.taker.as_str(), "1880000.00");
    assert_eq!(rows[1].share.total.maker.as_str(), "0.0009");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.contains("/api/v5/users/glp/historicalperformance"));
    assert_eq!(
        req.query(),
        Some("program=SPOT&begin=1751299200000&end=1753804800000&limit=31")
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_eligible_instruments_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":{"page":1,"pageSize":10,"total":1,"startIndex":0,"hasNextPage":false,"rows":[{"instType":"SPOT","instId":"BTC-USDT","instGroup":"G1","registeredClientCount":0,"dailyAvgPlatTv7d":"0","b3PriceLevel":"5","b3PriceQuoteSize":"25","requiredMarketShare":"0.05","requiredUptime":"0.7"}]}}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request = GlpCEligibleInstrumentsRequest::new("SPOT", 1, 10, 1).inst_id("BTC-USDT");
    let page = client
        .glp()
        .get_c_eligible_instruments(&request)
        .await
        .unwrap();

    assert_eq!(page.page, 1);
    assert_eq!(page.page_size, 10);
    assert_eq!(page.total, 1);
    assert_eq!(page.start_index, 0);
    assert!(!page.has_next_page);
    assert_eq!(page.rows.len(), 1);
    let row = &page.rows[0];
    assert_eq!(row.inst_type, "SPOT");
    assert_eq!(row.inst_id, "BTC-USDT");
    assert_eq!(row.inst_group, "G1");
    assert_eq!(row.registered_client_count, 0);
    assert_eq!(row.daily_avg_plat_tv7d.as_str(), "0");
    assert_eq!(row.b3_price_level.as_str(), "5");
    assert_eq!(row.b3_price_quote_size.as_str(), "25");
    assert_eq!(row.required_market_share.as_str(), "0.05");
    assert_eq!(row.required_uptime.as_str(), "0.7");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.contains("/api/v5/users/glp-c/instruments"));
    assert_eq!(
        req.query(),
        Some("instType=SPOT&page=1&pageSize=10&filterType=1&instId=BTC-USDT")
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_enroll_instruments_posts_body_and_decodes_result() {
    let body = r#"{"code":"0","msg":"","data":{"enrolledInsts":[{"instType":"SPOT","instId":"BTC-USDT"}],"failedInsts":[{"instType":"PERP","instId":"BTC-USDT"}]}}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request = GlpCEnrollInstrumentsRequest::new(vec![
        GlpCInstrumentSpec::new("SPOT", "BTC-USDT"),
        GlpCInstrumentSpec::new("PERP", "BTC-USDT"),
    ]);
    let res = client.glp().enroll_c_instruments(&request).await.unwrap();

    assert_eq!(res.enrolled_insts.len(), 1);
    assert_eq!(res.enrolled_insts[0].inst_type, "SPOT");
    assert_eq!(res.enrolled_insts[0].inst_id, "BTC-USDT");
    assert_eq!(res.failed_insts.len(), 1);
    assert_eq!(res.failed_insts[0].inst_type, "PERP");
    assert_eq!(res.failed_insts[0].inst_id, "BTC-USDT");

    let req = mock.captured();
    assert_eq!(req.method, Method::POST);
    assert!(req.uri.ends_with("/api/v5/users/glp-c/enroll-instruments"));
    let sent: serde_json::Value = serde_json::from_str(req.body_str()).unwrap();
    assert_eq!(
        sent,
        serde_json::json!({
            "instsToEnroll": [
                {"instType": "SPOT", "instId": "BTC-USDT"},
                {"instType": "PERP", "instId": "BTC-USDT"}
            ]
        })
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_enrollment_stats_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":{"totalInstCount":500,"registeredInstCount":40,"availableInstCount":460}}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request = GlpCEnrollmentStatsRequest::new("SPOT");
    let stats = client.glp().get_c_enrollment_stats(&request).await.unwrap();

    assert_eq!(stats.total_inst_count, 500);
    assert_eq!(stats.registered_inst_count, 40);
    assert_eq!(stats.available_inst_count, 460);

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(req.uri.contains("/api/v5/users/glp-c/enroll/stats"));
    assert_eq!(req.query(), Some("instType=SPOT"));
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_minute_assessment_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"instIdCode":"10459","instType":"PERP","instId":"BTC-USDT-SWAP","minuteTs":"1795154460000","bilateralWeightedShare":"0.0600000000","threshold":"0.05","minuteStatus":"QUALIFIED","reasonCode":"QUALIFIED","participantBidOriginalQuoteSizeUsd":"2300","participantAskOriginalQuoteSizeUsd":"2300","participantBidWeightedQuoteSizeUsd":"3050","participantAskWeightedQuoteSizeUsd":"3250","levels":[{"level":"1","multiplier":"2","bidQuoteSizeUsd":"1000","askQuoteSizeUsd":"1200","bidMultipliedSizeUsd":"2000","askMultipliedSizeUsd":"2400"},{"level":"2","multiplier":"1","bidQuoteSizeUsd":"800","askQuoteSizeUsd":"600","bidMultipliedSizeUsd":"800","askMultipliedSizeUsd":"600"},{"level":"3","multiplier":"0.5","bidQuoteSizeUsd":"500","askQuoteSizeUsd":"500","bidMultipliedSizeUsd":"250","askMultipliedSizeUsd":"250"}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request =
        GlpCMinuteAssessmentRequest::by_inst_id_code("10459", 1_795_154_460_000, 1_795_154_519_999)
            .inst_type("PERP");
    let rows = client
        .glp()
        .get_c_minute_assessment(&request)
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.inst_id_code, "10459");
    assert_eq!(row.inst_type, "PERP");
    assert_eq!(row.inst_id, "BTC-USDT-SWAP");
    assert_eq!(row.minute_ts.as_str(), "1795154460000");
    assert_eq!(row.bilateral_weighted_share.as_str(), "0.0600000000");
    assert_eq!(row.threshold.as_str(), "0.05");
    assert_eq!(row.minute_status, "QUALIFIED");
    assert_eq!(row.reason_code, "QUALIFIED");
    assert_eq!(row.participant_bid_original_quote_size_usd.as_str(), "2300");
    assert_eq!(row.participant_ask_original_quote_size_usd.as_str(), "2300");
    assert_eq!(row.participant_bid_weighted_quote_size_usd.as_str(), "3050");
    assert_eq!(row.participant_ask_weighted_quote_size_usd.as_str(), "3250");
    assert_eq!(row.levels.len(), 3);
    assert_eq!(row.levels[0].level, "1");
    assert_eq!(row.levels[0].multiplier.as_str(), "2");
    assert_eq!(row.levels[0].bid_multiplied_size_usd.as_str(), "2000");
    assert_eq!(row.levels[2].multiplier.as_str(), "0.5");
    assert_eq!(row.levels[2].ask_multiplied_size_usd.as_str(), "250");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(
        req.uri
            .contains("/api/v5/users/glp-c/quote-assessment/minute")
    );
    assert_eq!(
        req.query(),
        Some("instType=PERP&instIdCode=10459&beginTs=1795154460000&endTs=1795154519999")
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_hourly_instrument_assessment_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"instIdCode":"10459","instType":"PERP","instId":"BTC-USDT-SWAP","assessmentHour":"1795154400000","instGroup":"G1","threshold":"0.05","requiredHourlyUptime":"0.7","qualifiedMinutes":"1","notQualifiedMinutes":"1","hourlyUptime":"0.0166666667","hourStatus":"DELAYED","intendedEffectiveHour":"1795158000000","finalizedAt":"","minuteStatusDetail":[{"minuteTs":"1795154400000","minuteStatus":"NOT_QUALIFIED","reasonCode":"BELOW_THRESHOLD"},{"minuteTs":"1795154460000","minuteStatus":"QUALIFIED","reasonCode":"QUALIFIED"}]}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request = GlpCHourlyInstrumentAssessmentRequest::by_inst_id_code(
        "10459",
        1_795_154_400_000,
        1_795_157_999_999,
    )
    .inst_type("PERP");
    let rows = client
        .glp()
        .get_c_hourly_instrument_assessment(&request)
        .await
        .unwrap();

    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!(row.inst_id_code, "10459");
    assert_eq!(row.inst_type, "PERP");
    assert_eq!(row.inst_id, "BTC-USDT-SWAP");
    assert_eq!(row.assessment_hour.as_str(), "1795154400000");
    assert_eq!(row.inst_group, "G1");
    assert_eq!(row.threshold.as_str(), "0.05");
    assert_eq!(row.required_hourly_uptime.as_str(), "0.7");
    assert_eq!(row.qualified_minutes.as_str(), "1");
    assert_eq!(row.not_qualified_minutes.as_str(), "1");
    assert_eq!(row.hourly_uptime.as_str(), "0.0166666667");
    assert_eq!(row.hour_status, "DELAYED");
    assert_eq!(row.intended_effective_hour.as_str(), "1795158000000");
    assert!(row.finalized_at.is_empty());
    assert_eq!(row.minute_status_detail.len(), 2);
    assert_eq!(row.minute_status_detail[0].minute_status, "NOT_QUALIFIED");
    assert_eq!(row.minute_status_detail[0].reason_code, "BELOW_THRESHOLD");
    assert_eq!(row.minute_status_detail[1].minute_status, "QUALIFIED");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(
        req.uri
            .contains("/api/v5/users/glp-c/quote-assessment/hour/instrument")
    );
    assert_eq!(
        req.query(),
        Some("instType=PERP&instIdCode=10459&beginTs=1795154400000&endTs=1795157999999")
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_hourly_assessment_summary_matches_official_example() {
    let body = r#"{"code":"0","msg":"","data":[{"assessmentHour":"1795150800000","instType":"SWAP","state":"finalized","registeredInstCount":"47","qualifiedInstCount":"23","qualifiedInstRatio":"0.4893617021","tier":"3","intendedEffectiveHour":"1795154400000"},{"assessmentHour":"1795158000000","instType":"SWAP","state":"in_progress","registeredInstCount":"47","qualifiedInstCount":"0","qualifiedInstRatio":"0.0000000000","tier":"","intendedEffectiveHour":"1795161600000"}]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let request = GlpCHourlyAssessmentSummaryRequest::new(1_795_150_800_000, 1_795_158_000_000)
        .inst_type("PERP");
    let rows = client
        .glp()
        .get_c_hourly_assessment_summary(&request)
        .await
        .unwrap();

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].assessment_hour.as_str(), "1795150800000");
    assert_eq!(rows[0].inst_type, "SWAP");
    assert_eq!(rows[0].state, "finalized");
    assert_eq!(rows[0].registered_inst_count.as_str(), "47");
    assert_eq!(rows[0].qualified_inst_count.as_str(), "23");
    assert_eq!(rows[0].qualified_inst_ratio.as_str(), "0.4893617021");
    assert_eq!(rows[0].tier, "3");
    assert_eq!(rows[0].intended_effective_hour.as_str(), "1795154400000");

    assert_eq!(rows[1].state, "in_progress");
    assert_eq!(rows[1].qualified_inst_count.as_str(), "0");
    assert_eq!(rows[1].tier, "");
    assert_eq!(rows[1].intended_effective_hour.as_str(), "1795161600000");

    let req = mock.captured();
    assert_eq!(req.method, Method::GET);
    assert!(
        req.uri
            .contains("/api/v5/users/glp-c/quote-assessment/hour/summary")
    );
    assert_eq!(
        req.query(),
        Some("instType=PERP&beginTs=1795150800000&endTs=1795158000000")
    );
    assert!(req.is_signed());
}

#[tokio::test]
async fn glp_c_assessment_queries_support_inst_id_and_omitted_inst_type() {
    let body = r#"{"code":"0","msg":"","data":[]}"#;
    let mock = MockTransport::new(body);
    let client = signed_client(mock.clone());

    let min_req = GlpCMinuteAssessmentRequest::by_inst_id(
        "BTC-USDT-SWAP",
        1_795_154_460_000,
        1_795_154_519_999,
    );
    let rows = client
        .glp()
        .get_c_minute_assessment(&min_req)
        .await
        .unwrap();
    assert!(rows.is_empty());
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("instId=BTC-USDT-SWAP&beginTs=1795154460000&endTs=1795154519999")
    );
    assert!(req.is_signed());

    let hour_req = GlpCHourlyInstrumentAssessmentRequest::by_inst_id(
        "BTC-USDT",
        1_795_154_400_000,
        1_795_157_999_999,
    )
    .inst_id_code("10459")
    .inst_id("BTC-USDT-SWAP");
    let rows = client
        .glp()
        .get_c_hourly_instrument_assessment(&hour_req)
        .await
        .unwrap();
    assert!(rows.is_empty());
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("instId=BTC-USDT-SWAP&instIdCode=10459&beginTs=1795154400000&endTs=1795157999999")
    );
    assert!(req.is_signed());

    let summary_req = GlpCHourlyAssessmentSummaryRequest::new(1_795_150_800_000, 1_795_158_000_000);
    let rows = client
        .glp()
        .get_c_hourly_assessment_summary(&summary_req)
        .await
        .unwrap();
    assert!(rows.is_empty());
    let req = mock.captured();
    assert_eq!(
        req.query(),
        Some("beginTs=1795150800000&endTs=1795158000000")
    );
    assert!(req.is_signed());
}
