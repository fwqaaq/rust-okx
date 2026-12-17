use serde::{Serialize, Serializer};

/// Serialize an optional string list as one comma-separated query value
/// (`serde_urlencoded` cannot encode sequences).
fn serialize_comma_separated<S>(
    value: &Option<Vec<String>>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match value {
        Some(items) => serializer.serialize_str(&items.join(",")),
        None => serializer.serialize_none(),
    }
}

/// Time range for a CPS affiliate performance summary.
///
/// Query parameters other than the ones below are rejected by OKX as a
/// parameter error. `begin` and `end` must be supplied together, and only
/// with `period_type = "custom"` or with `period_type` omitted (supplying
/// both then selects `custom`; omitting both selects `total`).
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceSummaryRequest {
    /// Stats window: `last_7d`, `last_30d`, `this_month`, `last_month`,
    /// `total`, `today`, `this_week`, or `custom` (with `begin` and `end`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Custom-window start (Unix milliseconds); the server extracts its UTC
    /// calendar date, inclusive. Required with `end` when
    /// `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Custom-window end (Unix milliseconds); the server extracts its UTC
    /// calendar date, inclusive. Required with `begin` when
    /// `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// Request selecting one invitee.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteeDetailRequest {
    /// Invitee user ID (master account UID; returned metrics include master and sub-accounts).
    pub uid: String,
    /// Stats window for `volPeriod` in the response: `last_7d`, `last_30d`,
    /// `this_month`, `last_month`, `total`, `today`, or `this_week`.
    ///
    /// When omitted, `volPeriod` is omitted from the response. `custom` is not
    /// supported on this endpoint (passing `custom` or an unknown value returns
    /// OKX error `51000`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
}

impl InviteeDetailRequest {
    /// Create an invitee-detail query for a master account UID.
    pub fn new(uid: impl Into<String>) -> Self {
        Self {
            uid: uid.into(),
            period_type: None,
        }
    }

    /// Set the stats window (`periodType`) used to populate `volPeriod`.
    pub fn period_type(mut self, period_type: impl Into<String>) -> Self {
        self.period_type = Some(period_type.into());
        self
    }
}

/// Filters for the paginated CPS invitee list.
///
/// Query parameters other than the ones below are rejected by OKX as a
/// parameter error; in particular the former `keyword` parameter was removed
/// on 2026-12-07 — use `uid` for exact UID lookup.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteeListRequest {
    /// 1-indexed page number (default `1`; empty, non-numeric, or
    /// non-positive values are treated as `1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Items per page (default `100`, maximum `1000`; a numeric value above
    /// `1000` is rejected, non-numeric values fall back to the default, and
    /// values below `1` are treated as `1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// Stats window: `last_7d`, `last_30d`, `this_month`, `last_month`,
    /// `total`, `today`, `this_week`, or `custom` (with `begin` and `end`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Custom-window start (Unix milliseconds); the server extracts its UTC
    /// calendar date, inclusive. Must be supplied together with `end`, and
    /// only with `period_type = "custom"` or `period_type` omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Custom-window end (Unix milliseconds); the server extracts its UTC
    /// calendar date, inclusive. Must be supplied together with `begin`, and
    /// only with `period_type = "custom"` or `period_type` omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Commission category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commission_category: Option<String>,
    /// Sort field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_dir: Option<String>,
    /// KYC status filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kyc_status: Option<String>,
    /// Sub-affiliate user ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sub_affiliate_uid: Option<String>,
    /// External user UIDs for exact match (same `uid` returned in responses).
    ///
    /// Accepts a single UID or up to 100 comma-separated UIDs; unknown UIDs are
    /// silently skipped (if none resolve, an empty page is returned).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    /// Inclusive lower bound on `joinTime` (Unix milliseconds).
    ///
    /// Must be sent together with `join_time_end` (independent of
    /// `period_type`/`begin`/`end`); span must not exceed 90 days and cannot
    /// be earlier than 180 days ago.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join_time_begin: Option<String>,
    /// Inclusive upper bound on `joinTime` (Unix milliseconds).
    ///
    /// Must be sent together with `join_time_begin` (span <= 90 days, not
    /// earlier than 180 days ago).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join_time_end: Option<String>,
}

/// Filters for CPS affiliate invitation links.
///
/// Query parameters other than the ones below are rejected by OKX as a
/// parameter error.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkListRequest {
    /// Page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// Link type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_type: Option<String>,
    /// Link status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_status: Option<String>,
}

/// Filters for co-inviter links.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoInviterListRequest {
    /// Page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// Link status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_status: Option<String>,
}

/// Filters for sub-affiliate accounts.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubAffiliateListRequest {
    /// Page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// User ID, email, or phone search keyword.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    /// Commission category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commission_category: Option<String>,
    /// Sort field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    /// Sort direction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_dir: Option<String>,
}

/// Request checking whether a UID is currently your direct invitee.
///
/// Shared by the CPS and TVB invitee-relation endpoints; the relation itself
/// does not depend on the incentive model. An empty, malformed, or unknown
/// `uid` returns `isInvitedByMe = false` rather than a parameter error.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteeRelationRequest {
    /// Public UID to check (one UID per request).
    pub uid: String,
}

impl InviteeRelationRequest {
    /// Create an invitee-relation query for a public UID.
    pub fn new(uid: impl Into<String>) -> Self {
        Self { uid: uid.into() }
    }
}

/// Time range for a TVB affiliate performance summary.
///
/// Query parameters other than the ones below are rejected by OKX as a
/// parameter error. `begin` and `end` must be supplied together, and only
/// with `period_type = "custom"` or with `period_type` omitted (supplying
/// both then selects `custom`; omitting both selects `total`). A custom
/// window must span at most 90 days and start no earlier than 180 days ago.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvbPerformanceSummaryRequest {
    /// Stats window: `last_7d`, `last_30d`, `this_month`, `last_month`,
    /// `this_week`, `today`, `total` (default), or `custom` (with `begin`
    /// and `end`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Custom-window start (Unix milliseconds, inclusive). Required with
    /// `end` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Custom-window end (Unix milliseconds, inclusive). Required with
    /// `begin` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// Time range for the TVB bonus breakdown by fee tier.
///
/// The `begin`/`end` pairing and unknown-parameter rules match
/// [`TvbPerformanceSummaryRequest`].
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvbTierBreakdownRequest {
    /// Stats window: `last_7d`, `last_30d`, `this_month`, `last_month`,
    /// `this_week`, `today`, `total` (default), or `custom` (with `begin`
    /// and `end`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Custom-window start (Unix milliseconds, inclusive). Required with
    /// `end` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Custom-window end (Unix milliseconds, inclusive). Required with
    /// `begin` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
}

/// Filters for the paginated TVB invitee list.
///
/// Query parameters other than the ones below are rejected by OKX as a
/// parameter error. `begin` and `end` must be supplied together, and only
/// with `period_type = "custom"` or with `period_type` omitted; a custom
/// window must span at most 90 days and start no earlier than 180 days ago.
/// Unlike the CPS list, explicitly supplied empty, non-numeric, or
/// non-positive `page`/`limit` values are rejected.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvbInviteeListRequest {
    /// Stats window for the metric fields: `last_7d`, `last_30d`,
    /// `this_month`, `last_month`, `this_week`, `today`, `total` (default),
    /// or `custom` (with `begin` and `end`). The window may also drop
    /// invitees without matching activity from the returned rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Custom-window start (Unix milliseconds, inclusive). Required with
    /// `end` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Custom-window end (Unix milliseconds, inclusive). Required with
    /// `begin` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// Fee-tier code filter(s): `0` = Regular, `10`-`18` = VIP 1-VIP 9
    /// (numeric codes, distinct from the response `level` display name).
    /// Sent as one comma-separated `feeTier` query value.
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_comma_separated"
    )]
    pub fee_tier: Option<Vec<String>>,
    /// Trade product type for the volume metrics: `ALL` (default), `SPOT`,
    /// `DERIVATIVE`, or `BSC`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trade_type: Option<String>,
    /// Exact match on one positive numeric invitee UID. Omitted, empty, or
    /// whitespace-only applies no filter; a comma-separated value is accepted
    /// only when every item is the same UID. Combined with `uids` by
    /// intersection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    /// Comma-separated positive numeric invitee UIDs (up to 100 unique after
    /// de-duplication). Empty values/tokens, spaces, and non-numeric or
    /// non-positive items are rejected; unknown or non-invitee UIDs are
    /// simply not returned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uids: Option<String>,
    /// Account-region filter: `1` = HK, `2` = EU, `3` = US; `0` or omitted
    /// is treated as `2`. An empty string or any other value is rejected.
    #[serde(skip_serializing_if = "Option::is_none", rename = "inviteeSiteDC")]
    pub invitee_site_dc: Option<String>,
    /// Sort field: `joinTime` (default), `validDepAmt`, or `validVol`.
    /// Sorting by `validVol`/`validDepAmt` requires the corresponding
    /// visibility permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    /// Sort order: `asc` or `desc` (default).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_dir: Option<String>,
    /// 1-indexed page number (default `1`; an explicit value must be a
    /// positive integer).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Items per page (default `100`, maximum `1000`; an explicit value must
    /// be a positive integer no greater than `1000`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
}

/// Request selecting one TVB invitee.
///
/// Query parameters other than `uid` are rejected by OKX as a parameter
/// error.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvbInviteeDetailRequest {
    /// Invitee UID (a single positive numeric UID; missing or malformed
    /// values are rejected).
    pub uid: String,
}

impl TvbInviteeDetailRequest {
    /// Create a TVB invitee-detail query for an invitee UID.
    pub fn new(uid: impl Into<String>) -> Self {
        Self { uid: uid.into() }
    }
}

/// Filters for TVB affiliate invitation links.
///
/// Query parameters other than the ones below are rejected by OKX as a
/// parameter error. `begin` and `end` must be supplied together, and only
/// with `period_type = "custom"` or with `period_type` omitted; a custom
/// window must span at most 90 days and start no earlier than 180 days ago.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TvbLinkListRequest {
    /// Stats window for the metric fields: `last_7d`, `last_30d`,
    /// `this_month`, `last_month`, `this_week`, `today`, `total` (default),
    /// or `custom` (with `begin` and `end`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Custom-window start (Unix milliseconds, inclusive). Required with
    /// `end` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Custom-window end (Unix milliseconds, inclusive). Required with
    /// `begin` when `period_type = "custom"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
    /// 1-indexed page number (default `1`; non-numeric values fall back
    /// to `1`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Items per page (default `100`, clamped to `[1, 100]`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// Link kind filter: `standard` or `co_inviter` (omit for all types).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_type: Option<String>,
    /// Link status: `normal` or `abnormal`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_status: Option<String>,
}
