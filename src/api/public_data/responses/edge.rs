use crate::model::{NumberString, deserialize_vec_or_empty_string};
use serde::Deserialize;

/// Option summary row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct OptionSummary {
    /// Value returned by OKX in the `instType` field.
    #[serde(default)]
    pub inst_type: String,
    /// Value returned by OKX in the `instId` field.
    #[serde(default)]
    pub inst_id: String,
    /// Value returned by OKX in the `uly` field.
    #[serde(default)]
    pub uly: String,
    /// Value returned by OKX in the `instFamily` field.
    #[serde(default)]
    pub inst_family: String,
    /// Value returned by OKX in the `delta` field.
    #[serde(default)]
    pub delta: NumberString,
    /// Value returned by OKX in the `gamma` field.
    #[serde(default)]
    pub gamma: NumberString,
    /// Value returned by OKX in the `vega` field.
    #[serde(default)]
    pub vega: NumberString,
    /// Value returned by OKX in the `theta` field.
    #[serde(default)]
    pub theta: NumberString,
    /// Value returned by OKX in the `deltaBs` field.
    #[serde(default)]
    pub delta_bs: NumberString,
    /// Value returned by OKX in the `gammaBs` field.
    #[serde(default)]
    pub gamma_bs: NumberString,
    /// Value returned by OKX in the `vegaBs` field.
    #[serde(default)]
    pub vega_bs: NumberString,
    /// Value returned by OKX in the `thetaBs` field.
    #[serde(default)]
    pub theta_bs: NumberString,
    /// Value returned by OKX in the `lever` field.
    #[serde(default)]
    pub lever: NumberString,
    /// Value returned by OKX in the `markVol` field.
    #[serde(default)]
    pub mark_vol: NumberString,
    /// Value returned by OKX in the `realVol` field.
    #[serde(default)]
    pub real_vol: NumberString,
    /// Value returned by OKX in the `volLv` field.
    #[serde(default)]
    pub vol_lv: NumberString,
    /// Value returned by OKX in the `bidVol` field.
    #[serde(default)]
    pub bid_vol: NumberString,
    /// Value returned by OKX in the `askVol` field.
    #[serde(default)]
    pub ask_vol: NumberString,
    /// Value returned by OKX in the `fwdPx` field.
    #[serde(default)]
    pub fwd_px: NumberString,
    /// Value returned by OKX in the `ts` field.
    #[serde(default)]
    pub ts: NumberString,
}

/// Estimated delivery or exercise price row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EstimatedPrice {
    /// Value returned by OKX in the `instType` field.
    #[serde(default)]
    pub inst_type: String,
    /// Value returned by OKX in the `instId` field.
    #[serde(default)]
    pub inst_id: String,
    /// Value returned by OKX in the `settlePx` field.
    #[serde(default)]
    pub settle_px: NumberString,
    /// Value returned by OKX in the `ts` field.
    #[serde(default)]
    pub ts: NumberString,
}

/// Discount tier returned for interest-free quota calculations (legacy format).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DiscountLevel {
    /// Value returned by OKX in the `discountRate` field.
    #[serde(default)]
    pub discount_rate: NumberString,
    /// Value returned by OKX in the `minAmt` field.
    #[serde(default)]
    pub min_amt: NumberString,
    /// Value returned by OKX in the `maxAmt` field.
    #[serde(default)]
    pub max_amt: NumberString,
}

/// Discount tier returned in the `details` array.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DiscountDetail {
    /// Value returned by OKX in the `discountRate` field.
    #[serde(default)]
    pub discount_rate: NumberString,
    /// Value returned by OKX in the `liqPenaltyRate` field.
    #[serde(default)]
    pub liq_penalty_rate: NumberString,
    /// Value returned by OKX in the `minAmt` field.
    #[serde(default)]
    pub min_amt: NumberString,
    /// Value returned by OKX in the `maxAmt` field.
    #[serde(default)]
    pub max_amt: NumberString,
    /// Value returned by OKX in the `tier` field.
    #[serde(default)]
    pub tier: String,
    /// Value returned by OKX in the `disCcyEq` field.
    #[serde(default)]
    pub dis_ccy_eq: NumberString,
}

/// Discount-rate and interest-free quota row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DiscountRateInterestFreeQuota {
    /// Value returned by OKX in the `ccy` field.
    #[serde(default)]
    pub ccy: String,
    /// Value returned by OKX in the `amt` field.
    #[serde(default)]
    pub amt: NumberString,
    /// Value returned by OKX in the `discountLv` field (discount level ID).
    #[serde(default)]
    pub discount_lv: String,
    /// Value returned by OKX in the `details` field.
    #[serde(default)]
    pub details: Vec<DiscountDetail>,
    /// Value returned by OKX in the `collateralRestrict` field.
    #[serde(default)]
    pub collateral_restrict: bool,
    /// Value returned by OKX in the `minDiscountRate` field.
    #[serde(default)]
    pub min_discount_rate: NumberString,
}

/// Per-currency base rate and quota.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LoanQuotaBasic {
    /// Value returned by OKX in the `ccy` field.
    #[serde(default)]
    pub ccy: String,
    /// Value returned by OKX in the `rate` field.
    #[serde(default)]
    pub rate: NumberString,
    /// Value returned by OKX in the `quota` field.
    #[serde(default)]
    pub quota: NumberString,
}

/// User-level quota coefficient.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LoanQuotaLevel {
    /// Value returned by OKX in the `level` field.
    #[serde(default)]
    pub level: String,
    /// Value returned by OKX in the `loanQuotaCoef` field.
    #[serde(default)]
    pub loan_quota_coef: NumberString,
    /// Value returned by OKX in the `irDiscount` field.
    #[serde(default)]
    pub ir_discount: NumberString,
}

/// Currency with a customized interest rate.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LoanQuotaConfiguredCurrency {
    /// Value returned by OKX in the `ccy` field.
    #[serde(default)]
    pub ccy: String,
    /// Value returned by OKX in the `rate` field.
    #[serde(default)]
    pub rate: NumberString,
}

/// Customized absolute loan quota.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct LoanQuotaConfig {
    /// Value returned by OKX in the `ccy` field.
    #[serde(default)]
    pub ccy: String,
    /// Value returned by OKX in the `stgyType` field.
    #[serde(default)]
    pub stgy_type: String,
    /// Value returned by OKX in the `quota` field.
    #[serde(default)]
    pub quota: NumberString,
    /// Value returned by OKX in the `level` field.
    #[serde(default)]
    pub level: String,
}

/// Interest-rate and loan-quota response row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InterestRateLoanQuota {
    /// Value returned by OKX in the `basic` field.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub basic: Vec<LoanQuotaBasic>,
    /// Value returned by OKX in the `vip` field.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub vip: Vec<LoanQuotaLevel>,
    /// Value returned by OKX in the `regular` field.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub regular: Vec<LoanQuotaLevel>,
    /// Value returned by OKX in the `configCcyList` field.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub config_ccy_list: Vec<LoanQuotaConfiguredCurrency>,
    /// Value returned by OKX in the `config` field.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub config: Vec<LoanQuotaConfig>,
}

/// VIP interest-rate loan quota row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct VipInterestRateLoanQuota {
    /// Value returned by OKX in the `ccy` field.
    #[serde(default)]
    pub ccy: String,
    /// Value returned by OKX in the `level` field.
    #[serde(default)]
    pub level: String,
    /// Value returned by OKX in the `rate` field.
    #[serde(default)]
    pub rate: NumberString,
    /// Value returned by OKX in the `quota` field.
    #[serde(default)]
    pub quota: NumberString,
}

/// A single price range and tick-size definition.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TickBandDetail {
    /// Value returned by OKX in the `minPx` field.
    #[serde(default)]
    pub min_px: NumberString,
    /// Value returned by OKX in the `maxPx` field.
    #[serde(default)]
    pub max_px: NumberString,
    /// Value returned by OKX in the `tickSz` field.
    #[serde(default)]
    pub tick_sz: NumberString,
}

/// Instrument tick-band row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InstrumentTickBand {
    /// Value returned by OKX in the `instType` field.
    #[serde(default)]
    pub inst_type: String,
    /// Value returned by OKX in the `instFamily` field.
    #[serde(default)]
    pub inst_family: String,
    /// Value returned by OKX in the `tickBand` field.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub tick_band: Vec<TickBandDetail>,
    /// Value returned by OKX in the `ts` field.
    #[serde(default)]
    pub ts: NumberString,
}

/// Public option-trade row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PublicOptionTrade {
    /// Value returned by OKX in the `instId` field.
    #[serde(default)]
    pub inst_id: String,
    /// Value returned by OKX in the `tradeId` field.
    #[serde(default)]
    pub trade_id: String,
    /// Value returned by OKX in the `px` field.
    #[serde(default)]
    pub px: NumberString,
    /// Value returned by OKX in the `sz` field.
    #[serde(default)]
    pub sz: NumberString,
    /// Value returned by OKX in the `side` field.
    #[serde(default)]
    pub side: String,
    /// Value returned by OKX in the `fillVol` field.
    #[serde(default)]
    pub fill_vol: NumberString,
    /// Value returned by OKX in the `fwdPx` field.
    #[serde(default)]
    pub fwd_px: NumberString,
    /// Value returned by OKX in the `idxPx` field.
    #[serde(default)]
    pub idx_px: NumberString,
    /// Value returned by OKX in the `markPx` field.
    #[serde(default)]
    pub mark_px: NumberString,
    /// Value returned by OKX in the `ts` field.
    #[serde(default)]
    pub ts: NumberString,
}

/// Market-data history row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MarketDataHistory {
    /// Value returned by OKX in the `module` field.
    #[serde(default)]
    pub module: String,
    /// Value returned by OKX in the `instType` field.
    #[serde(default)]
    pub inst_type: String,
    /// Value returned by OKX in the `instId` field.
    #[serde(default)]
    pub inst_id: String,
    /// Value returned by OKX in the `dateAggrType` field.
    #[serde(default)]
    pub date_aggr_type: String,
    /// Value returned by OKX in the `value` field.
    #[serde(default)]
    pub value: NumberString,
    /// Value returned by OKX in the `ts` field.
    #[serde(default)]
    pub ts: NumberString,
}

/// MM Program instrument-type classification row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct MmInstrumentType {
    /// Value returned by OKX in the `instId` field.
    #[serde(default)]
    pub inst_id: String,
    /// Value returned by OKX in the `instType` field.
    #[serde(default)]
    pub inst_type: String,
    /// Value returned by OKX in the `pairType` field (MM Program classification type).
    #[serde(default)]
    pub pair_type: String,
}

/// Macro-economic calendar row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EconomicCalendar {
    /// Value returned by OKX in the `calendarId` field.
    #[serde(default)]
    pub calendar_id: String,
    /// Value returned by OKX in the `date` field (Unix milliseconds).
    #[serde(default)]
    pub date: NumberString,
    /// Value returned by OKX in the `region` field.
    #[serde(default)]
    pub region: String,
    /// Value returned by OKX in the `category` field.
    #[serde(default)]
    pub category: String,
    /// Value returned by OKX in the `event` field.
    #[serde(default)]
    pub event: String,
    /// Value returned by OKX in the `refDate` field (Unix milliseconds).
    #[serde(default)]
    pub ref_date: NumberString,
    /// Value returned by OKX in the `actual` field.
    #[serde(default)]
    pub actual: String,
    /// Value returned by OKX in the `previous` field.
    #[serde(default)]
    pub previous: String,
    /// Value returned by OKX in the `forecast` field.
    #[serde(default)]
    pub forecast: String,
    /// Value returned by OKX in the `dateSpan` field.
    #[serde(default)]
    pub date_span: String,
    /// Value returned by OKX in the `importance` field.
    #[serde(default)]
    pub importance: String,
    /// Value returned by OKX in the `uTime` field (Unix milliseconds).
    #[serde(default)]
    pub u_time: NumberString,
    /// Value returned by OKX in the `prevInitial` field.
    #[serde(default)]
    pub prev_initial: String,
    /// Value returned by OKX in the `ccy` field.
    #[serde(default)]
    pub ccy: String,
    /// Value returned by OKX in the `unit` field.
    #[serde(default)]
    pub unit: String,
}

/// Historical swap-premium row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PremiumHistory {
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Premium index.
    #[serde(default)]
    pub premium: NumberString,
    /// Data generation time in Unix milliseconds.
    #[serde(default)]
    pub ts: NumberString,
}

/// Settlement metadata for an event-contract series.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventContractSettlement {
    /// Settlement method.
    #[serde(default)]
    pub method: String,
    /// Whether the market may settle before its expiration time.
    #[serde(default)]
    pub close_early: bool,
    /// Settlement source name.
    #[serde(default)]
    pub src_name: String,
    /// Price underlying in OKX instrument format.
    #[serde(default)]
    pub underlying: String,
}

/// Event-contract series metadata.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventContractSeries {
    /// Series ID.
    #[serde(default)]
    pub series_id: String,
    /// Series frequency.
    #[serde(default)]
    pub freq: String,
    /// Series title.
    #[serde(default)]
    pub title: String,
    /// Series category.
    #[serde(default)]
    pub category: String,
    /// Settlement metadata.
    #[serde(default)]
    pub settlement: EventContractSettlement,
}

/// Prediction-market event metadata.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventContractEvent {
    /// Series ID.
    #[serde(default)]
    pub series_id: String,
    /// Event ID.
    #[serde(default)]
    pub event_id: String,
    /// Strike-price fixing time in Unix milliseconds.
    #[serde(default)]
    pub fix_time: NumberString,
    /// Event strike time in Unix milliseconds.
    #[serde(default)]
    pub exp_time: NumberString,
    /// Event state.
    #[serde(default)]
    pub state: String,
}

/// Prediction-market instrument metadata.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EventContractMarket {
    /// Series ID.
    #[serde(default)]
    pub series_id: String,
    /// Event ID.
    #[serde(default)]
    pub event_id: String,
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Listing time in Unix milliseconds.
    #[serde(default)]
    pub list_time: NumberString,
    /// Strike-price fixing time in Unix milliseconds.
    #[serde(default)]
    pub fix_time: NumberString,
    /// Strike time in Unix milliseconds.
    #[serde(default)]
    pub exp_time: NumberString,
    /// Market state.
    #[serde(default)]
    pub state: String,
    /// Whether the market has been disputed.
    #[serde(default)]
    pub disputed: bool,
    /// Market outcome.
    #[serde(default)]
    pub outcome: String,
    /// Minimum expiration value that produces a YES outcome.
    #[serde(default)]
    pub floor_strike: NumberString,
    /// Maximum expiration value that produces a YES outcome.
    #[serde(default)]
    pub cap_strike: NumberString,
    /// Final settlement value.
    #[serde(default)]
    pub settle_value: NumberString,
    /// Hit direction for `hit` settlement methods.
    #[serde(default)]
    pub hit_dir: String,
}

/// Public single-leg block-trade row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct PublicBlockTrade {
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Trade ID.
    #[serde(default)]
    pub trade_id: String,
    /// Trade price.
    #[serde(default)]
    pub px: NumberString,
    /// Trade quantity.
    #[serde(default)]
    pub sz: NumberString,
    /// Trade side.
    #[serde(default)]
    pub side: String,
    /// Implied volatility for options.
    #[serde(default)]
    pub fill_vol: NumberString,
    /// Forward price for options.
    #[serde(default)]
    pub fwd_px: NumberString,
    /// Index price for derivatives.
    #[serde(default)]
    pub idx_px: NumberString,
    /// Mark price for derivatives.
    #[serde(default)]
    pub mark_px: NumberString,
    /// Group RFQ ID.
    #[serde(default)]
    pub group_id: String,
    /// Trade time in Unix milliseconds.
    #[serde(default)]
    pub ts: NumberString,
}

/// Estimated futures settlement information.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct EstimatedSettlementInfo {
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Next settlement time in Unix milliseconds.
    #[serde(default)]
    pub next_settle_time: NumberString,
    /// Estimated settlement price.
    #[serde(default)]
    pub est_settle_px: NumberString,
    /// Data return time in Unix milliseconds.
    #[serde(default)]
    pub ts: NumberString,
}

/// Per-instrument futures settlement detail.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SettlementHistoryDetail {
    /// Instrument ID.
    #[serde(default)]
    pub inst_id: String,
    /// Settlement price.
    #[serde(default)]
    pub settle_px: NumberString,
}

/// Futures settlement-history row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SettlementHistory {
    /// Settlement time in Unix milliseconds.
    #[serde(default)]
    pub ts: NumberString,
    /// Instrument settlement details.
    #[serde(default)]
    pub details: Vec<SettlementHistoryDetail>,
}

/// Delta-hedge currency mapping row returned by `GET /api/v5/public/delta-hedge-currencies`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct DeltaHedgeCurrency {
    /// Currency, e.g. `AAPL` or `ETH`.
    #[serde(default)]
    pub ccy: String,
    /// Currencies sharing the same underlying asset that can form a Delta hedge relationship with `ccy`.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub hedge_ccy: Vec<String>,
}

/// Cash dividend details inside [`CorporateAction`].
///
/// Live OKX responses currently return `cashDividend` as a formatted summary
/// string (for example `"USD 0.27 / share"`), which deserializes into
/// [`Self::cash_dividend`]. Object payloads (both `{"cashDividend": "..."}`
/// and the documented `gross`/`net`/`ccy`/`exDate`/`recordDate`/`paymentDate`
/// fields) are also supported.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "CorporateActionCashDividendRaw")]
#[non_exhaustive]
pub struct CorporateActionCashDividend {
    /// Formatted cash dividend summary returned by live OKX responses, e.g. `"USD 0.27 / share"`.
    pub cash_dividend: String,
    /// Gross dividend amount per share (documented field; may be empty in live summaries).
    pub gross: NumberString,
    /// Net dividend amount per share (documented field; may be empty in live summaries).
    pub net: NumberString,
    /// Dividend currency, e.g. `USD`.
    pub ccy: String,
    /// Ex-dividend date in Unix milliseconds.
    pub ex_date: NumberString,
    /// Record date in Unix milliseconds.
    pub record_date: NumberString,
    /// Payment date in Unix milliseconds.
    pub payment_date: NumberString,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CorporateActionCashDividendDetail {
    #[serde(default)]
    cash_dividend: String,
    #[serde(default)]
    gross: NumberString,
    #[serde(default)]
    net: NumberString,
    #[serde(default)]
    ccy: String,
    #[serde(default)]
    ex_date: NumberString,
    #[serde(default)]
    record_date: NumberString,
    #[serde(default)]
    payment_date: NumberString,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
enum CorporateActionCashDividendRaw {
    Summary(String),
    Detail(CorporateActionCashDividendDetail),
}

impl From<CorporateActionCashDividendRaw> for CorporateActionCashDividend {
    fn from(raw: CorporateActionCashDividendRaw) -> Self {
        match raw {
            CorporateActionCashDividendRaw::Summary(cash_dividend) => Self {
                cash_dividend,
                ..Self::default()
            },
            CorporateActionCashDividendRaw::Detail(detail) => Self {
                cash_dividend: detail.cash_dividend,
                gross: detail.gross,
                net: detail.net,
                ccy: detail.ccy,
                ex_date: detail.ex_date,
                record_date: detail.record_date,
                payment_date: detail.payment_date,
            },
        }
    }
}

fn deserialize_optional_cash_dividend<'de, D>(
    deserializer: D,
) -> Result<Option<CorporateActionCashDividend>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<CorporateActionCashDividend>::deserialize(deserializer)?;
    Ok(opt.filter(|div| {
        !(div.cash_dividend.is_empty()
            && div.gross.is_empty()
            && div.net.is_empty()
            && div.ccy.is_empty()
            && div.ex_date.is_empty()
            && div.record_date.is_empty()
            && div.payment_date.is_empty())
    }))
}

/// Affected OKX instrument and its trading state inside [`CorporateAction`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CorporateActionInstrument {
    /// Instrument ID, e.g. `AAPL-USDT-SWAP`.
    #[serde(default)]
    pub inst_id: String,
    /// Instrument trading state (`live`, `rebase`, `post_only`, `suspend`).
    #[serde(default)]
    pub state: String,
}

/// Corporate action event returned by `GET /api/v5/public/corporate-actions`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CorporateAction {
    /// Corporate action event ID.
    #[serde(default)]
    pub ca_event_id: String,
    /// Event version number, e.g. `1`. Incremented when event details are updated.
    #[serde(default)]
    pub event_version: u64,
    /// Underlying stock ticker, e.g. `AAPL`.
    #[serde(default)]
    pub underlying: String,
    /// Bloomberg Global Identifier (`bbGlobalId`).
    #[serde(default)]
    pub bb_global_id: String,
    /// Exchange MIC code where the stock is listed, e.g. `XNAS`.
    #[serde(default)]
    pub exchange: String,
    /// Corporate action type (`CASH_DIVIDEND`, `STOCK_SPLIT`, `REVERSE_STOCK_SPLIT`, `STOCK_DIVIDEND`, `SPINOFF`).
    #[serde(default)]
    pub action_type: String,
    /// Corporate action classification (`DIVIDEND`, `SPLIT`, `RENAME`).
    #[serde(default)]
    pub ca_class: String,
    /// Dividend size classification (`PENDING`, `SMALL`, `MEDIUM`, `LARGE`). Only applicable when `action_type` is `CASH_DIVIDEND`.
    #[serde(default)]
    pub dividend_size: String,
    /// Cash dividend details. Only present when `action_type` is `CASH_DIVIDEND`.
    #[serde(default, deserialize_with = "deserialize_optional_cash_dividend")]
    pub cash_dividend: Option<CorporateActionCashDividend>,
    /// Source ratio for stock splits. Only applicable when `action_type` involves splits; empty otherwise.
    #[serde(default)]
    pub ratio_from: NumberString,
    /// Target ratio for stock splits. Only applicable when `action_type` involves splits; empty otherwise.
    #[serde(default)]
    pub ratio_to: NumberString,
    /// Event processing status (`UPCOMING`, `SCHEDULED`, `PREPARING`, `PRE_PAUSE`, `PROGRESSING`, `COMPLETED`).
    #[serde(default)]
    pub status: String,
    /// Planned cutover time in Unix milliseconds (documented field; live responses may instead populate `planned_cutover_at`).
    #[serde(default)]
    pub cutover_time: NumberString,
    /// Planned cutover timestamp in ISO-8601 UTC format returned by live OKX responses, e.g. `"2026-12-11T01:00:00Z"`.
    #[serde(default)]
    pub planned_cutover_at: String,
    /// Affected OKX instruments and their trading states.
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    pub instruments: Vec<CorporateActionInstrument>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CorporateActionsObject {
    #[serde(default)]
    data_status: String,
    #[serde(default)]
    data_as_of: String,
    #[serde(default)]
    next_after: Option<String>,
    #[serde(default, deserialize_with = "deserialize_vec_or_empty_string")]
    events: Vec<CorporateAction>,
}

#[derive(Debug, Clone)]
enum CorporateActionsRaw {
    Object(CorporateActionsObject),
    WrappedObject([CorporateActionsObject; 1]),
    List(Vec<CorporateAction>),
}

impl<'de> Deserialize<'de> for CorporateActionsRaw {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        match value {
            serde_json::Value::Object(map) => {
                CorporateActionsObject::deserialize(serde_json::Value::Object(map))
                    .map(Self::Object)
                    .map_err(serde::de::Error::custom)
            }
            serde_json::Value::Array(mut items) => {
                if items.is_empty() {
                    Ok(Self::List(Vec::new()))
                } else if items.len() == 1
                    && items[0].as_object().is_some_and(|map| {
                        map.contains_key("events")
                            || map.contains_key("dataStatus")
                            || map.contains_key("dataAsOf")
                            || map.contains_key("nextAfter")
                    })
                {
                    let first = items.swap_remove(0);
                    let obj = CorporateActionsObject::deserialize(first)
                        .map_err(serde::de::Error::custom)?;
                    Ok(Self::WrappedObject([obj]))
                } else {
                    Vec::<CorporateAction>::deserialize(serde_json::Value::Array(items))
                        .map(Self::List)
                        .map_err(serde::de::Error::custom)
                }
            }
            _ => Err(serde::de::Error::custom(
                "expected corporate actions object or array",
            )),
        }
    }
}

/// Corporate actions payload returned by `GET /api/v5/public/corporate-actions`.
///
/// Live OKX responses return a single-element array wrapping an object
/// (`[{"dataStatus", "dataAsOf", "nextAfter", "events"}]`). Bare wrapper objects
/// and the OKX API reference flat array of [`CorporateAction`] items also
/// deserialize into [`CorporateActions`].
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(from = "CorporateActionsRaw")]
#[non_exhaustive]
pub struct CorporateActions {
    /// Data status reported by the live endpoint, e.g. `"SUCCESS"`, or empty when deserialized from a flat array.
    pub data_status: String,
    /// Snapshot timestamp in ISO-8601 UTC format reported by the live endpoint, or empty when omitted.
    pub data_as_of: String,
    /// Pagination cursor (`nextAfter`) for fetching the next page via `after`, when present.
    pub next_after: Option<String>,
    /// Corporate action events.
    pub events: Vec<CorporateAction>,
}

impl From<CorporateActionsRaw> for CorporateActions {
    fn from(raw: CorporateActionsRaw) -> Self {
        match raw {
            CorporateActionsRaw::Object(obj) | CorporateActionsRaw::WrappedObject([obj]) => Self {
                data_status: obj.data_status,
                data_as_of: obj.data_as_of,
                next_after: obj.next_after.filter(|s| !s.is_empty()),
                events: obj.events,
            },
            CorporateActionsRaw::List(events) => Self {
                events,
                ..Self::default()
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_summary_ignores_future_fields() {
        let row: OptionSummary = serde_json::from_str(
            r#"{"instType":"OPTION","instId":"BTC-USD-1-C","delta":"0.5","futureField":"ok"}"#,
        )
        .unwrap();
        assert_eq!(row.inst_type, "OPTION");
        assert_eq!(row.inst_id, "BTC-USD-1-C");
    }
}
