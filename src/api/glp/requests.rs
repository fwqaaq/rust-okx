use std::borrow::Cow;

use serde::Serialize;

/// Query parameters for [`Glp::get_v2_details`](crate::api::glp::Glp::get_v2_details).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpV2DetailsRequest<'a> {
    /// Product and trading-side identifier (`14`..`19`).
    pub biz_id: Cow<'a, str>,
}

impl<'a> GlpV2DetailsRequest<'a> {
    /// Create a GLP v2 assessment details query for a `bizId`.
    pub fn new(biz_id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            biz_id: biz_id.into(),
        }
    }
}

/// Query parameters for [`Glp::get_v2_performance_history`](crate::api::glp::Glp::get_v2_performance_history).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpV2PerformanceHistoryRequest<'a> {
    /// Product and trading-side identifier (`14`..`19`).
    pub biz_id: Cow<'a, str>,
}

impl<'a> GlpV2PerformanceHistoryRequest<'a> {
    /// Create a GLP v2 performance history query for a `bizId`.
    pub fn new(biz_id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            biz_id: biz_id.into(),
        }
    }
}

/// Query parameters for [`Glp::get_historical_performance`](crate::api::glp::Glp::get_historical_performance).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpHistoricalPerformanceRequest<'a> {
    /// GLP business line identifier (`SPOT`, `PERP`, `FUT_NTO`).
    pub program: Cow<'a, str>,
    /// Inclusive begin date filter (Unix timestamp in milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<Cow<'a, str>>,
    /// Inclusive end date filter (Unix timestamp in milliseconds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<Cow<'a, str>>,
    /// Maximum number of records per page (default `31`, max `100`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl<'a> GlpHistoricalPerformanceRequest<'a> {
    /// Create a daily GLP historical performance query for a `program`.
    pub fn new(program: impl Into<Cow<'a, str>>) -> Self {
        Self {
            program: program.into(),
            begin: None,
            end: None,
            limit: None,
        }
    }

    /// Set the inclusive begin date filter (Unix timestamp in milliseconds).
    pub fn begin(mut self, begin: impl Into<Cow<'a, str>>) -> Self {
        self.begin = Some(begin.into());
        self
    }

    /// Set the inclusive end date filter (Unix timestamp in milliseconds).
    pub fn end(mut self, end: impl Into<Cow<'a, str>>) -> Self {
        self.end = Some(end.into());
        self
    }

    /// Set the maximum number of records returned per page.
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// Query parameters for [`Glp::get_c_eligible_instruments`](crate::api::glp::Glp::get_c_eligible_instruments) (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCEligibleInstrumentsRequest<'a> {
    /// Instrument type (`SPOT`, `PERP`).
    pub inst_type: Cow<'a, str>,
    /// Page number, starting from `1`.
    pub page: u32,
    /// Number of results per page (max `100`).
    pub page_size: u32,
    /// Filter type (`1`: all eligible instruments, `2`: registered, `3`: open for registration).
    pub filter_type: u32,
    /// Instrument ID filter (for example `BTC-USDT`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_id: Option<Cow<'a, str>>,
}

impl<'a> GlpCEligibleInstrumentsRequest<'a> {
    /// Create a GLP-C eligible instruments query (Beta).
    pub fn new(
        inst_type: impl Into<Cow<'a, str>>,
        page: u32,
        page_size: u32,
        filter_type: u32,
    ) -> Self {
        Self {
            inst_type: inst_type.into(),
            page,
            page_size,
            filter_type,
            inst_id: None,
        }
    }

    /// Filter by a specific instrument ID (for example `BTC-USDT`).
    pub fn inst_id(mut self, inst_id: impl Into<Cow<'a, str>>) -> Self {
        self.inst_id = Some(inst_id.into());
        self
    }
}

/// Single instrument entry in [`GlpCEnrollInstrumentsRequest`] (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCInstrumentSpec<'a> {
    /// Instrument type (`SPOT`, `PERP`).
    pub inst_type: Cow<'a, str>,
    /// Instrument ID (for example `BTC-USDT`).
    pub inst_id: Cow<'a, str>,
}

impl<'a> GlpCInstrumentSpec<'a> {
    /// Create a GLP-C instrument enrollment specification (Beta).
    pub fn new(inst_type: impl Into<Cow<'a, str>>, inst_id: impl Into<Cow<'a, str>>) -> Self {
        Self {
            inst_type: inst_type.into(),
            inst_id: inst_id.into(),
        }
    }
}

/// Request body for [`Glp::enroll_c_instruments`](crate::api::glp::Glp::enroll_c_instruments) (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCEnrollInstrumentsRequest<'a> {
    /// Instruments to enroll in GLP-C.
    pub insts_to_enroll: Vec<GlpCInstrumentSpec<'a>>,
}

impl<'a> GlpCEnrollInstrumentsRequest<'a> {
    /// Create a GLP-C instrument enrollment request (Beta).
    pub fn new(insts_to_enroll: Vec<GlpCInstrumentSpec<'a>>) -> Self {
        Self { insts_to_enroll }
    }
}

/// Query parameters for [`Glp::get_c_enrollment_stats`](crate::api::glp::Glp::get_c_enrollment_stats) (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCEnrollmentStatsRequest<'a> {
    /// Instrument type (`SPOT`, `PERP`).
    pub inst_type: Cow<'a, str>,
}

impl<'a> GlpCEnrollmentStatsRequest<'a> {
    /// Create a GLP-C enrollment statistics query (Beta).
    pub fn new(inst_type: impl Into<Cow<'a, str>>) -> Self {
        Self {
            inst_type: inst_type.into(),
        }
    }
}

/// Query parameters for [`Glp::get_c_minute_assessment`](crate::api::glp::Glp::get_c_minute_assessment) (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCMinuteAssessmentRequest<'a> {
    /// Instrument type (`SPOT`, `PERP`, including X-Perp).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_type: Option<Cow<'a, str>>,
    /// Instrument ID, e.g. `BTC-USDT-SWAP`. Either `inst_id` or `inst_id_code` is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_id: Option<Cow<'a, str>>,
    /// Instrument ID code, e.g. `10459`. If both are passed, OKX uses `inst_id_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_id_code: Option<Cow<'a, str>>,
    /// Start time (Unix timestamp in milliseconds, within the last 72 hours).
    pub begin_ts: u64,
    /// End time (Unix timestamp in milliseconds, not later than the request time).
    pub end_ts: u64,
}

impl<'a> GlpCMinuteAssessmentRequest<'a> {
    /// Create a GLP-C minute assessment query by instrument ID (`instId`) (Beta).
    pub fn by_inst_id(inst_id: impl Into<Cow<'a, str>>, begin_ts: u64, end_ts: u64) -> Self {
        Self {
            inst_type: None,
            inst_id: Some(inst_id.into()),
            inst_id_code: None,
            begin_ts,
            end_ts,
        }
    }

    /// Create a GLP-C minute assessment query by instrument ID code (`instIdCode`) (Beta).
    pub fn by_inst_id_code(
        inst_id_code: impl Into<Cow<'a, str>>,
        begin_ts: u64,
        end_ts: u64,
    ) -> Self {
        Self {
            inst_type: None,
            inst_id: None,
            inst_id_code: Some(inst_id_code.into()),
            begin_ts,
            end_ts,
        }
    }

    /// Filter by instrument type (`SPOT`, `PERP`, including X-Perp).
    pub fn inst_type(mut self, inst_type: impl Into<Cow<'a, str>>) -> Self {
        self.inst_type = Some(inst_type.into());
        self
    }

    /// Set the instrument ID (`instId`).
    pub fn inst_id(mut self, inst_id: impl Into<Cow<'a, str>>) -> Self {
        self.inst_id = Some(inst_id.into());
        self
    }

    /// Set the instrument ID code (`instIdCode`).
    pub fn inst_id_code(mut self, inst_id_code: impl Into<Cow<'a, str>>) -> Self {
        self.inst_id_code = Some(inst_id_code.into());
        self
    }
}

/// Query parameters for [`Glp::get_c_hourly_instrument_assessment`](crate::api::glp::Glp::get_c_hourly_instrument_assessment) (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCHourlyInstrumentAssessmentRequest<'a> {
    /// Instrument type (`SPOT`, `PERP`, including X-Perp).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_type: Option<Cow<'a, str>>,
    /// Instrument ID, e.g. `BTC-USDT-SWAP`. Either `inst_id` or `inst_id_code` is required.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_id: Option<Cow<'a, str>>,
    /// Instrument ID code, e.g. `10459`. If both are passed, OKX uses `inst_id_code`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_id_code: Option<Cow<'a, str>>,
    /// Start time (Unix timestamp in milliseconds, within the last 72 hours).
    pub begin_ts: u64,
    /// End time (Unix timestamp in milliseconds, not later than the request time).
    pub end_ts: u64,
}

impl<'a> GlpCHourlyInstrumentAssessmentRequest<'a> {
    /// Create a GLP-C hourly instrument assessment query by instrument ID (`instId`) (Beta).
    pub fn by_inst_id(inst_id: impl Into<Cow<'a, str>>, begin_ts: u64, end_ts: u64) -> Self {
        Self {
            inst_type: None,
            inst_id: Some(inst_id.into()),
            inst_id_code: None,
            begin_ts,
            end_ts,
        }
    }

    /// Create a GLP-C hourly instrument assessment query by instrument ID code (`instIdCode`) (Beta).
    pub fn by_inst_id_code(
        inst_id_code: impl Into<Cow<'a, str>>,
        begin_ts: u64,
        end_ts: u64,
    ) -> Self {
        Self {
            inst_type: None,
            inst_id: None,
            inst_id_code: Some(inst_id_code.into()),
            begin_ts,
            end_ts,
        }
    }

    /// Filter by instrument type (`SPOT`, `PERP`, including X-Perp).
    pub fn inst_type(mut self, inst_type: impl Into<Cow<'a, str>>) -> Self {
        self.inst_type = Some(inst_type.into());
        self
    }

    /// Set the instrument ID (`instId`).
    pub fn inst_id(mut self, inst_id: impl Into<Cow<'a, str>>) -> Self {
        self.inst_id = Some(inst_id.into());
        self
    }

    /// Set the instrument ID code (`instIdCode`).
    pub fn inst_id_code(mut self, inst_id_code: impl Into<Cow<'a, str>>) -> Self {
        self.inst_id_code = Some(inst_id_code.into());
        self
    }
}

/// Query parameters for [`Glp::get_c_hourly_assessment_summary`](crate::api::glp::Glp::get_c_hourly_assessment_summary) (Beta).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlpCHourlyAssessmentSummaryRequest<'a> {
    /// Instrument type (`SPOT`, `PERP`, including X-Perp). If omitted, both are returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inst_type: Option<Cow<'a, str>>,
    /// Start time (Unix timestamp in milliseconds, within the last 72 hours).
    pub begin_ts: u64,
    /// End time (Unix timestamp in milliseconds, not later than the request time; may include current hour).
    pub end_ts: u64,
}

impl<'a> GlpCHourlyAssessmentSummaryRequest<'a> {
    /// Create a GLP-C hourly assessment summary query (Beta).
    pub fn new(begin_ts: u64, end_ts: u64) -> Self {
        Self {
            inst_type: None,
            begin_ts,
            end_ts,
        }
    }

    /// Filter by instrument type (`SPOT`, `PERP`, including X-Perp).
    pub fn inst_type(mut self, inst_type: impl Into<Cow<'a, str>>) -> Self {
        self.inst_type = Some(inst_type.into());
        self
    }
}
