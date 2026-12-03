use serde::Serialize;

/// Time range for an affiliate performance summary.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PerformanceSummaryRequest {
    /// Period type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Inclusive range start timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Inclusive range end timestamp.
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

/// Filters for the paginated invitee list.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteeListRequest {
    /// Page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Page size.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<String>,
    /// Period type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_type: Option<String>,
    /// Inclusive range start timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub begin: Option<String>,
    /// Inclusive range end timestamp.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<String>,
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

/// Filters for affiliate invitation links.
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
