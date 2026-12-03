use serde::Deserialize;

use crate::model::NumberString;

/// Active GLP-A / GLP-B enrollments and overview data.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2Overview {
    /// Active GLP enrollments. Empty when none are available.
    #[serde(default)]
    pub programs: Vec<GlpV2Program>,
}

/// Overview of one active GLP-A or GLP-B program enrollment.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2Program {
    /// Product and trading-side identifier (`14`..`19`).
    #[serde(default)]
    pub biz_id: String,
    /// GLP program name (`GLP_A` or `GLP_B`).
    #[serde(default)]
    pub program: String,
    /// Trading side (`MAKER` or `TAKER`).
    #[serde(default)]
    pub side: String,
    /// GLP product category (`SPOT`, `PERP`, or `FUT_NTO`).
    #[serde(default)]
    pub instrument: String,
    /// GLP tier currently in effect, or empty string when unavailable.
    #[serde(default)]
    pub current_tier: String,
    /// Estimated GLP tier based on latest assessment, or empty string when unavailable.
    #[serde(default)]
    pub est_next_tier: String,
    /// Estimated tier outcome (`disqualify`, `downgrade`, `qualify`, `upgrade`), or empty string when unavailable.
    #[serde(default)]
    pub est_next_status: String,
    /// Earliest date on which a downgrade can take effect (Unix ms), or empty string when not applicable.
    #[serde(default)]
    pub grace_period_end_time: NumberString,
    /// Market-share thresholds for GLP tiers.
    #[serde(default)]
    pub requirement: Vec<GlpV2Requirement>,
    /// Week-to-date performance by trading date.
    #[serde(default)]
    pub performance: Vec<GlpV2OverviewPerformance>,
}

/// Market-share requirement for a single GLP tier.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2Requirement {
    /// GLP tier name.
    #[serde(default)]
    pub tier: String,
    /// Required market share as a decimal fraction, or `None` when unavailable.
    #[serde(default)]
    pub share: Option<NumberString>,
}

/// Week-to-date performance entry inside [`GlpV2Program`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2OverviewPerformance {
    /// Trading date (Unix timestamp in milliseconds).
    #[serde(default)]
    pub date: NumberString,
    /// Assessment period containing this trading date (`PREVIOUS` or `CURRENT`).
    #[serde(default)]
    pub assess_period: String,
    /// Week-to-date market share as a decimal fraction, or `None` when unavailable.
    #[serde(default)]
    pub share: Option<NumberString>,
    /// Week-to-date trading volume, or `None` when unavailable.
    #[serde(default)]
    pub vol: Option<NumberString>,
}

/// GLP v2 daily and week-to-date assessment details for one `bizId`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2Details {
    /// Start of the assessment period (Unix timestamp in milliseconds).
    #[serde(default)]
    pub assess_start_time: NumberString,
    /// End of the assessment period (Unix timestamp in milliseconds).
    #[serde(default)]
    pub assess_end_time: NumberString,
    /// Daily and week-to-date performance rows.
    #[serde(default)]
    pub performance: Vec<GlpV2DailyPerformance>,
}

/// Daily and cumulative performance metrics inside [`GlpV2Details`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2DailyPerformance {
    /// Trading date (Unix timestamp in milliseconds).
    #[serde(default)]
    pub date: NumberString,
    /// Daily unadjusted trading volume (GLP-A and Expiry Futures & Nitro), or `None` when unavailable.
    #[serde(default)]
    pub orig_vol: Option<NumberString>,
    /// Daily unadjusted market share as a decimal fraction, or `None` when unavailable.
    #[serde(default)]
    pub orig_share: Option<NumberString>,
    /// Daily weighted Type B trading volume (GLP-B Spot / Perpetuals), or `None` when unavailable.
    #[serde(default)]
    pub adj_vol: Option<NumberString>,
    /// Daily adjusted share as a decimal fraction (GLP-B Spot / Perpetuals), or `None` when unavailable.
    #[serde(default)]
    pub adj_share: Option<NumberString>,
    /// Week-to-date trading volume before weighting, or `None` when unavailable.
    #[serde(default)]
    pub acc_orig_vol: Option<NumberString>,
    /// Week-to-date market share as a decimal fraction before weighting, or `None` when unavailable.
    #[serde(default)]
    pub acc_orig_share: Option<NumberString>,
    /// Adjusted week-to-date trading volume, or `None` when unavailable.
    #[serde(default)]
    pub acc_adj_vol: Option<NumberString>,
    /// Adjusted week-to-date market share as a decimal fraction, or `None` when unavailable.
    #[serde(default)]
    pub acc_adj_share: Option<NumberString>,
}

/// GLP v2 weekly assessment history for one `bizId`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2PerformanceHistory {
    /// Weekly assessment results. Empty when no history is available.
    #[serde(default)]
    pub performance: Vec<GlpV2WeeklyPerformance>,
}

/// Weekly GLP v2 assessment result row.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpV2WeeklyPerformance {
    /// Start of the assessment period (Unix timestamp in milliseconds).
    #[serde(default)]
    pub assess_start_time: NumberString,
    /// End of the assessment period (Unix timestamp in milliseconds).
    #[serde(default)]
    pub assess_end_time: NumberString,
    /// GLP tier used for this assessment.
    #[serde(default)]
    pub tier: String,
    /// Tier determined by this assessment, or empty string when unavailable.
    #[serde(default)]
    pub next_tier: String,
    /// Trading volume for the assessment period before weighting, or `None` when unavailable.
    #[serde(default)]
    pub acc_orig_vol: Option<NumberString>,
    /// Market share for the assessment period as a decimal fraction, or `None` when unavailable.
    #[serde(default)]
    pub acc_orig_share: Option<NumberString>,
    /// Adjusted trading volume for the assessment period, or `None` when unavailable.
    #[serde(default)]
    pub acc_adj_vol: Option<NumberString>,
    /// Adjusted market share for the assessment period as a decimal fraction, or `None` when unavailable.
    #[serde(default)]
    pub acc_adj_share: Option<NumberString>,
    /// Tier outcome (`disqualify`, `downgrade`, `qualify`, `upgrade`), or empty string when unavailable.
    #[serde(default)]
    pub assess_result: String,
}

/// Maker and taker metric pair inside a GLP performance category.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpMakerTakerMetric {
    /// Maker metric value (USD notional for volume, or decimal fraction for share).
    #[serde(default)]
    pub maker: NumberString,
    /// Taker metric value (USD notional for volume, or decimal fraction for share).
    #[serde(default)]
    pub taker: NumberString,
}

/// GLP trading volume breakdown by pool type.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpPerformanceVolume {
    /// Type A volume, or `None` for `FUT_NTO`.
    #[serde(default)]
    pub type_a: Option<GlpMakerTakerMetric>,
    /// Type B total volume, or `None` for `FUT_NTO`.
    #[serde(default)]
    pub type_b_total: Option<GlpMakerTakerMetric>,
    /// Doubled TradFi volume, or `None` for `FUT_NTO`.
    #[serde(default)]
    pub tradfi_x2: Option<GlpMakerTakerMetric>,
    /// Total volume across all pool types.
    #[serde(default)]
    pub total: GlpMakerTakerMetric,
}

/// GLP market share breakdown by pool type.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpPerformanceShare {
    /// Type A market share, or `None` for `FUT_NTO`.
    #[serde(default)]
    pub type_a: Option<GlpMakerTakerMetric>,
    /// Adjusted Type B market share, or `None` for `FUT_NTO`.
    #[serde(default)]
    pub type_b_adj: Option<GlpMakerTakerMetric>,
    /// Total market share across all pool types.
    #[serde(default)]
    pub total: GlpMakerTakerMetric,
}

/// Account identity block in [`GlpTodayPerformance`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpPerformanceAccount {
    /// Master account ID.
    #[serde(default)]
    pub master_account_id: String,
    /// Sibling account IDs in the same institutional group (excluding self).
    #[serde(default)]
    pub combined_account_ids: Vec<String>,
}

/// Daily GLP performance snapshot inside [`GlpTodayProgramPerformance`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpDailyPerformance {
    /// Daily trading volume by pool type.
    #[serde(default)]
    pub volume: GlpPerformanceVolume,
    /// Daily market share by pool type.
    #[serde(default)]
    pub share: GlpPerformanceShare,
}

/// Month-to-date GLP performance metrics inside [`GlpTodayProgramPerformance`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpMtdPerformance {
    /// Month-to-date trading volume by pool type.
    #[serde(default)]
    pub volume: GlpPerformanceVolume,
    /// Month-to-date market share by pool type.
    #[serde(default)]
    pub share: GlpPerformanceShare,
    /// Month-to-date qualification status (`QUALIFIED`, `UPGRADE`, `DOWNGRADE`).
    #[serde(default)]
    pub mtd_status: String,
    /// Maker and taker share in the qualifying pool.
    #[serde(default)]
    pub qualifying_share: GlpMakerTakerMetric,
}

/// Performance metrics for one enrolled GLP program in [`GlpTodayPerformance`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpTodayProgramPerformance {
    /// GLP business line identifier (`SPOT`, `PERP`, `FUT_NTO`).
    #[serde(default)]
    pub program: String,
    /// Market maker business ID for this program.
    #[serde(default)]
    pub market_maker_business_id: String,
    /// Enrollment status (for example `ENROLLED`).
    #[serde(default)]
    pub enrollment_status: String,
    /// Current tier level ID.
    #[serde(default)]
    pub market_maker_level_id: String,
    /// Current tier display name (for example `Tier 1 Class A`).
    #[serde(default)]
    pub enrolled_tier_display: String,
    /// Pool that determines the current tier (`TYPE_A`, `TYPE_B_ADJ`, `TYPE_A_AND_B`).
    #[serde(default)]
    pub qualifying_pool: String,
    /// Keys of qualifying rows for UI highlighting (for example `["TOTAL"]`).
    #[serde(default)]
    pub qualifying_rows: Vec<String>,
    /// Daily performance metrics.
    #[serde(default)]
    pub daily: GlpDailyPerformance,
    /// Month-to-date performance metrics.
    #[serde(default)]
    pub mtd: GlpMtdPerformance,
}

/// Current day and month-to-date GLP performance snapshot across enrolled programs.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpTodayPerformance {
    /// Whether data is available for `data_date`.
    #[serde(default)]
    pub data_ready: bool,
    /// Data snapshot date in `yyyy-MM-dd` format (UTC+8).
    #[serde(default)]
    pub data_date: String,
    /// Account identity block.
    #[serde(default)]
    pub account: GlpPerformanceAccount,
    /// Performance data for each enrolled GLP program, or empty when `data_ready` is false.
    #[serde(default)]
    pub programs: Vec<GlpTodayProgramPerformance>,
}

/// Daily historical GLP performance entry returned by `GET /api/v5/users/glp/historicalperformance`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpHistoricalPerformance {
    /// Date in `yyyy-MM-dd` format (UTC+8).
    #[serde(default)]
    pub date: String,
    /// Daily trading volume by pool type.
    #[serde(default)]
    pub volume: GlpPerformanceVolume,
    /// Daily market share by pool type.
    #[serde(default)]
    pub share: GlpPerformanceShare,
}

/// Single eligible GLP-C instrument inside [`GlpCEligibleInstruments`] (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCEligibleInstrument {
    /// Instrument type (`SPOT`, `PERP`).
    #[serde(default)]
    pub inst_type: String,
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Instrument group (`G1`, `G2`, `G3`).
    #[serde(default)]
    pub inst_group: String,
    /// Number of clients registered for the instrument.
    #[serde(default)]
    pub registered_client_count: u64,
    /// 7-day daily average platform trading volume.
    #[serde(default)]
    pub daily_avg_plat_tv7d: NumberString,
    /// Average spread between the third-best ask and bid over the past 7 days, in basis points.
    #[serde(default)]
    pub b3_price_level: NumberString,
    /// Average combined bid and ask quote size across order book levels 1–3 over the past 7 days, in USD.
    #[serde(default)]
    pub b3_price_quote_size: NumberString,
    /// Required minute market share as a decimal fraction (for example `0.05` = 5%).
    #[serde(default)]
    pub required_market_share: NumberString,
    /// Required hourly uptime as a decimal fraction (for example `0.7` = 70%).
    #[serde(default)]
    pub required_uptime: NumberString,
}

/// Paginated GLP-C eligible instruments returned by `GET /api/v5/users/glp-c/instruments` (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCEligibleInstruments {
    /// Current page number.
    #[serde(default)]
    pub page: u32,
    /// Number of results per page.
    #[serde(default)]
    pub page_size: u32,
    /// Total number of results before pagination.
    #[serde(default)]
    pub total: u64,
    /// Zero-based offset of the current page: `(page - 1) * page_size`.
    #[serde(default)]
    pub start_index: u64,
    /// Whether there is a next page.
    #[serde(default)]
    pub has_next_page: bool,
    /// Instrument list (`[]` when there are no results).
    #[serde(default)]
    pub rows: Vec<GlpCEligibleInstrument>,
}

/// GLP-C instrument entry in [`GlpCEnrollInstrumentsResult`] (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCInstrument {
    /// Instrument type (`SPOT`, `PERP`).
    #[serde(default)]
    pub inst_type: String,
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
}

/// Result of enrolling instruments in GLP-C via `POST /api/v5/users/glp-c/enroll-instruments` (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCEnrollInstrumentsResult {
    /// Instruments enrolled successfully (includes instruments that were already enrolled).
    #[serde(default)]
    pub enrolled_insts: Vec<GlpCInstrument>,
    /// Instruments that failed to enroll because they are invalid or ineligible for the account.
    #[serde(default)]
    pub failed_insts: Vec<GlpCInstrument>,
}

/// GLP-C enrollment statistics returned by `GET /api/v5/users/glp-c/enroll/stats` (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCEnrollmentStats {
    /// Total number of instruments.
    #[serde(default)]
    pub total_inst_count: u64,
    /// Number of registered instruments.
    #[serde(default)]
    pub registered_inst_count: u64,
    /// Number of instruments open for registration (not necessarily `total_inst_count - registered_inst_count`).
    #[serde(default)]
    pub available_inst_count: u64,
}

/// Price-level quote details inside [`GlpCMinuteAssessment`] (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCQuoteLevel {
    /// Price level, starting from `1`.
    #[serde(default)]
    pub level: String,
    /// Weight of the price level.
    #[serde(default)]
    pub multiplier: NumberString,
    /// Bid quote size, in USD.
    #[serde(default)]
    pub bid_quote_size_usd: NumberString,
    /// Ask quote size, in USD.
    #[serde(default)]
    pub ask_quote_size_usd: NumberString,
    /// Weighted bid quote size (`bid_quote_size_usd * multiplier`), in USD.
    #[serde(default)]
    pub bid_multiplied_size_usd: NumberString,
    /// Weighted ask quote size (`ask_quote_size_usd * multiplier`), in USD.
    #[serde(default)]
    pub ask_multiplied_size_usd: NumberString,
}

/// Minute-level GLP-C quote assessment result returned by `GET /api/v5/users/glp-c/quote-assessment/minute` (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCMinuteAssessment {
    /// Instrument ID code.
    #[serde(default)]
    pub inst_id_code: String,
    /// Instrument type.
    #[serde(default)]
    pub inst_type: String,
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Start of the minute (Unix timestamp in milliseconds).
    #[serde(default)]
    pub minute_ts: NumberString,
    /// Bilateral weighted share (10 decimal places, e.g. `0.0600000000` means 6%).
    #[serde(default)]
    pub bilateral_weighted_share: NumberString,
    /// Share threshold for this minute.
    #[serde(default)]
    pub threshold: NumberString,
    /// Assessment status (`QUALIFIED` or `NOT_QUALIFIED`).
    #[serde(default)]
    pub minute_status: String,
    /// Assessment reason code (e.g. `QUALIFIED`, `BELOW_THRESHOLD`, `NO_CUSTOMER_QUOTE`, `MARKET_DENOMINATOR_ZERO`, `SOURCE_DATA_MISSING`, `SOURCE_DATA_INVALID`).
    #[serde(default)]
    pub reason_code: String,
    /// Total bid quote size, in USD.
    #[serde(default)]
    pub participant_bid_original_quote_size_usd: NumberString,
    /// Total ask quote size, in USD.
    #[serde(default)]
    pub participant_ask_original_quote_size_usd: NumberString,
    /// Total weighted bid quote size, in USD.
    #[serde(default)]
    pub participant_bid_weighted_quote_size_usd: NumberString,
    /// Total weighted ask quote size, in USD.
    #[serde(default)]
    pub participant_ask_weighted_quote_size_usd: NumberString,
    /// Details by price level. Empty when there are no details.
    #[serde(default)]
    pub levels: Vec<GlpCQuoteLevel>,
}

/// Minute qualification summary inside [`GlpCHourlyInstrumentAssessment`] (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCMinuteStatusDetail {
    /// Start of the minute (Unix timestamp in milliseconds).
    #[serde(default)]
    pub minute_ts: NumberString,
    /// Assessment status (`QUALIFIED` or `NOT_QUALIFIED`).
    #[serde(default)]
    pub minute_status: String,
    /// Assessment reason code.
    #[serde(default)]
    pub reason_code: String,
}

/// Hourly GLP-C quote assessment result for one instrument returned by `GET /api/v5/users/glp-c/quote-assessment/hour/instrument` (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCHourlyInstrumentAssessment {
    /// Instrument ID code.
    #[serde(default)]
    pub inst_id_code: String,
    /// Instrument type.
    #[serde(default)]
    pub inst_type: String,
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Start of the assessment hour (Unix timestamp in milliseconds).
    #[serde(default)]
    pub assessment_hour: NumberString,
    /// Instrument group for this hour (`G1`, `G2`, `G3`).
    #[serde(default)]
    pub inst_group: String,
    /// Minute share threshold for this hour.
    #[serde(default)]
    pub threshold: NumberString,
    /// Required hourly uptime (e.g. `0.7` means 70%).
    #[serde(default)]
    pub required_hourly_uptime: NumberString,
    /// Number of qualified minutes.
    #[serde(default)]
    pub qualified_minutes: NumberString,
    /// Number of not-qualified minutes.
    #[serde(default)]
    pub not_qualified_minutes: NumberString,
    /// Hourly uptime (`qualified_minutes / 60`, 10 decimal places).
    #[serde(default)]
    pub hourly_uptime: NumberString,
    /// Hourly qualification status (`QUALIFIED`, `NOT_QUALIFIED`, `DELAYED`).
    #[serde(default)]
    pub hour_status: String,
    /// Hour in which the result is intended to take effect (Unix timestamp in milliseconds).
    #[serde(default)]
    pub intended_effective_hour: NumberString,
    /// Finalization time (Unix timestamp in milliseconds), or empty when `hour_status` is `DELAYED`.
    #[serde(default)]
    pub finalized_at: NumberString,
    /// Minute-level breakdown for this hour.
    #[serde(default)]
    pub minute_status_detail: Vec<GlpCMinuteStatusDetail>,
}

/// Hourly GLP-C quote assessment summary returned by `GET /api/v5/users/glp-c/quote-assessment/hour/summary` (Beta).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct GlpCHourlyAssessmentSummary {
    /// Start of the assessment hour (Unix timestamp in milliseconds).
    #[serde(default)]
    pub assessment_hour: NumberString,
    /// Instrument type (`SPOT`, `SWAP`, including X-Perp).
    #[serde(default)]
    pub inst_type: String,
    /// Assessment state (`in_progress`, `provisional`, `finalized`, `delayed`).
    #[serde(default)]
    pub state: String,
    /// Number of registered instruments assessed in this hour.
    #[serde(default)]
    pub registered_inst_count: NumberString,
    /// Number of qualified instruments.
    #[serde(default)]
    pub qualified_inst_count: NumberString,
    /// Qualified instrument ratio (`qualified_inst_count / registered_inst_count`, 10 decimal places).
    #[serde(default)]
    pub qualified_inst_ratio: NumberString,
    /// Calculated GLP-C tier (`1`..`4`), or empty when fewer than 10 instruments or unknown.
    #[serde(default)]
    pub tier: String,
    /// Hour in which the result is intended to take effect (Unix timestamp in milliseconds).
    #[serde(default)]
    pub intended_effective_hour: NumberString,
}
