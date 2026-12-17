use serde::Deserialize;

use crate::model::NumberString;

/// Performance for one affiliate commission category.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AffiliatePerformanceDetail {
    /// Commission category.
    #[serde(default)]
    pub commission_category: String,
    /// First-time trader count.
    #[serde(default)]
    pub first_trader_cnt: NumberString,
    /// Trader count.
    #[serde(default)]
    pub trader_cnt: NumberString,
    /// Trading volume.
    #[serde(default)]
    pub vol: NumberString,
    /// Commission amount.
    #[serde(default)]
    pub commission: NumberString,
}

/// Aggregate affiliate performance summary.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AffiliatePerformanceSummary {
    /// Last update timestamp.
    #[serde(default)]
    pub u_time: NumberString,
    /// Invitee count.
    #[serde(default)]
    pub invitee_cnt: NumberString,
    /// Deposit amount.
    #[serde(default)]
    pub dep_amt: NumberString,
    /// Performance by commission category.
    #[serde(default)]
    pub details: Vec<AffiliatePerformanceDetail>,
}

/// Detailed affiliate metrics for one invitee.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InviteeDetail {
    /// Invitee level relative to the affiliate.
    #[serde(default)]
    pub invitee_level: String,
    /// Rebate relationship creation timestamp.
    #[serde(default)]
    pub join_time: NumberString,
    /// Invitee self-rebate rate.
    #[serde(default)]
    pub invitee_rebate_rate: NumberString,
    /// Total commission earned from the invitee.
    #[serde(default)]
    pub total_commission: NumberString,
    /// First trade timestamp.
    #[serde(default)]
    pub first_trade_time: NumberString,
    /// Invitee trading fee level.
    #[serde(default)]
    pub level: String,
    /// Accumulated deposit amount.
    #[serde(default)]
    pub dep_amt: NumberString,
    /// Accumulated withdrawal amount.
    #[serde(default)]
    pub wd_amt: NumberString,
    /// Current-month trading volume.
    #[serde(default)]
    pub vol_month: NumberString,
    /// Lifetime trading volume.
    #[serde(default)]
    pub total_vol: NumberString,
    /// Trading volume within the selected `periodType` window, in USDT.
    ///
    /// Only returned when `periodType` is supplied in the request; omitted
    /// otherwise (defaults to empty). Returns `"0"` if the user has not traded
    /// in the window.
    #[serde(default)]
    pub vol_period: NumberString,
    /// Accumulated trading fee.
    #[serde(default)]
    pub acc_fee: NumberString,
    /// KYC2 verification timestamp.
    #[serde(default)]
    pub kyc_time: NumberString,
    /// User country or region.
    #[serde(default)]
    pub region: String,
    /// Name of the invitee's attributed invite channel. Falls back to the
    /// channel ID when the channel name is unavailable; empty when the
    /// invitee has no attributed channel.
    #[serde(default)]
    pub affiliate_code: String,
}

/// Invitee row in the affiliate list.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Invitee {
    /// Invitee user ID.
    #[serde(default)]
    pub uid: String,
    /// Country code.
    #[serde(default)]
    pub country: String,
    /// Join timestamp.
    #[serde(default)]
    pub join_time: NumberString,
    /// First trade timestamp.
    #[serde(default)]
    pub first_trade_time: NumberString,
    /// Invitation channel name.
    #[serde(default)]
    pub channel_name: String,
    /// Rebate rate.
    #[serde(default)]
    pub rebate_rate: NumberString,
    /// Fee tier rank.
    #[serde(default)]
    pub fee_tier_rank: NumberString,
    /// KYC status.
    #[serde(default)]
    pub kyc_status: String,
    /// KYC timestamp.
    #[serde(default)]
    pub kyc_time: NumberString,
    /// Deposit amount.
    #[serde(default)]
    pub dep_amt: NumberString,
    /// Total trading volume.
    #[serde(default)]
    pub total_vol: NumberString,
    /// Total trading fee.
    #[serde(default)]
    pub total_fee: NumberString,
    /// Total commission.
    #[serde(default)]
    pub total_commission: NumberString,
    /// Whether the invitee is compliant.
    #[serde(default)]
    pub is_compliant: bool,
}

/// Standard affiliate invitation link.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct AffiliateLink {
    /// Channel ID.
    #[serde(default)]
    pub channel_id: String,
    /// Channel name.
    #[serde(default)]
    pub channel_name: String,
    /// Invitation URL.
    #[serde(default)]
    pub join_link: String,
    /// Link type.
    #[serde(default)]
    pub link_type: String,
    /// Inviter commission rate.
    #[serde(default)]
    pub inviter_commission_rate: NumberString,
    /// Co-inviter commission rate.
    #[serde(default)]
    pub co_inviter_commission_rate: NumberString,
    /// Invitee discount rate.
    #[serde(default)]
    pub invitee_discount_rate: NumberString,
    /// Invitee count.
    #[serde(default)]
    pub invitee_cnt: NumberString,
    /// Trader count.
    #[serde(default)]
    pub trader_cnt: NumberString,
    /// Total commission.
    #[serde(default)]
    pub total_commission: NumberString,
    /// Commission earned in the last 24 hours.
    #[serde(default, rename = "commission24h")]
    pub commission_24h: NumberString,
    /// Creation timestamp.
    #[serde(default)]
    pub c_time: NumberString,
    /// Whether this is the default link.
    #[serde(default)]
    pub is_default: bool,
    /// Link status.
    #[serde(default)]
    pub link_status: String,
}

/// Co-inviter invitation link.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct CoInviterLink {
    /// Channel ID.
    #[serde(default)]
    pub channel_id: String,
    /// Channel name.
    #[serde(default)]
    pub channel_name: String,
    /// Invitation URL.
    #[serde(default)]
    pub join_link: String,
    /// Inviter commission rate.
    #[serde(default)]
    pub inviter_commission_rate: NumberString,
    /// Co-inviter commission rate.
    #[serde(default)]
    pub co_inviter_commission_rate: NumberString,
    /// Invitee discount rate.
    #[serde(default)]
    pub invitee_discount_rate: NumberString,
    /// Parent inviter display name.
    #[serde(default)]
    pub par_user_name: String,
    /// Co-inviter display name.
    #[serde(default)]
    pub co_user_name: String,
    /// Whether the link is compliant.
    #[serde(default)]
    pub is_compliant: bool,
    /// Link note.
    #[serde(default)]
    pub note: String,
    /// Whether this is the default link.
    #[serde(default)]
    pub is_default: bool,
    /// Total commission.
    #[serde(default)]
    pub total_commission: NumberString,
    /// Commission earned in the last 24 hours.
    #[serde(default, rename = "commission24h")]
    pub commission_24h: NumberString,
    /// Invitee count.
    #[serde(default)]
    pub invitee_cnt: NumberString,
    /// Trader count.
    #[serde(default)]
    pub trader_cnt: NumberString,
    /// Click count.
    #[serde(default)]
    pub click_cnt: NumberString,
    /// Total trading fee.
    #[serde(default)]
    pub total_fee: NumberString,
    /// Creation timestamp.
    #[serde(default)]
    pub c_time: NumberString,
    /// Channel assessment status.
    #[serde(default)]
    pub channel_assessment_status: String,
    /// Inviter channel status.
    #[serde(default)]
    pub inviter_channel_status: String,
    /// Co-inviter channel status.
    #[serde(default)]
    pub co_inviter_channel_status: String,
    /// Link status.
    #[serde(default)]
    pub link_status: String,
}

/// Sub-affiliate metrics.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct SubAffiliate {
    /// Sub-affiliate user ID.
    #[serde(default)]
    pub sub_affiliate_uid: String,
    /// Country code.
    #[serde(default)]
    pub country: String,
    /// Join timestamp.
    #[serde(default)]
    pub join_time: NumberString,
    /// Sub-affiliate level.
    #[serde(default)]
    pub sub_affiliate_level: String,
    /// Commission rate.
    #[serde(default)]
    pub commission_rate: NumberString,
    /// Whether the sub-affiliate is compliant.
    #[serde(default)]
    pub is_compliant: bool,
    /// Invitee count.
    #[serde(default)]
    pub invitee_cnt: NumberString,
    /// Trader count.
    #[serde(default)]
    pub trader_cnt: NumberString,
    /// Deposit amount.
    #[serde(default)]
    pub dep_amt: NumberString,
    /// Total trading volume.
    #[serde(default)]
    pub total_vol: NumberString,
    /// Total trading fee.
    #[serde(default)]
    pub total_fee: NumberString,
    /// Total commission.
    #[serde(default)]
    pub total_commission: NumberString,
}

/// Whether a UID is currently your direct invitee.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct InviteeRelation {
    /// Whether the UID currently has a valid direct invite relationship
    /// with you.
    #[serde(default)]
    pub is_invited_by_me: bool,
}

/// Aggregate TVB affiliate performance summary.
///
/// A metric field that is not visible to the caller is returned as an empty
/// string; a visible zero remains a numeric string representing zero.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbPerformanceSummary {
    /// Accrued TVB bonus in the selected window, in USDC (includes amounts
    /// still pending or suspended; may not equal the amount paid).
    #[serde(default)]
    pub trading_vol_bonus: NumberString,
    /// Valid trading volume in the selected window, in USDC.
    #[serde(default)]
    pub valid_vol: NumberString,
    /// Eligible (bonus-generating) trading volume in the selected window,
    /// in USDC.
    #[serde(default)]
    pub eligible_vol: NumberString,
    /// Distinct valid invitees in the selected window.
    #[serde(default)]
    pub valid_invitee_cnt: NumberString,
    /// Distinct valid invitees who traded in the selected window.
    #[serde(default)]
    pub valid_trader_cnt: NumberString,
    /// Distinct traders who generated bonus in the selected window.
    #[serde(default)]
    pub eligible_trader_cnt: NumberString,
    /// Deposits from valid invitees in the selected window, in USDC.
    #[serde(default)]
    pub valid_dep_amt: NumberString,
    /// Distinct valid invitees whose first-ever trade fell in the selected
    /// window (counted at most once; not comparable to the CPS
    /// `firstTraderCnt`).
    #[serde(default)]
    pub valid_first_trader_cnt: NumberString,
    /// Distinct valid invitees whose first-ever deposit fell in the selected
    /// window (counted at most once).
    #[serde(default)]
    pub valid_first_depositor_cnt: NumberString,
    /// Current bonus multiplier as a decimal ratio (e.g. `0.5` = 50%); not
    /// window-scoped.
    #[serde(default)]
    pub multiplier: NumberString,
    /// Settlement currency (constant `USDC`).
    #[serde(default)]
    pub ccy: String,
    /// Last data update timestamp (Unix milliseconds); empty when no data is
    /// available yet.
    #[serde(default)]
    pub u_time: NumberString,
}

/// TVB bonus for one invitee fee tier.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbTierBreakdownTier {
    /// Tier display label (`Regular User`, `VIP 1`-`VIP 5`; the programme
    /// caps at VIP 5).
    #[serde(default)]
    pub level: String,
    /// Valid trading volume in the selected window, in USDC.
    #[serde(default)]
    pub valid_vol: NumberString,
    /// Eligible (bonus-generating) trading volume in the selected window,
    /// in USDC.
    #[serde(default)]
    pub eligible_vol: NumberString,
    /// Fixed bonus rate for this tier, as a decimal (e.g. `0.00035`).
    #[serde(default)]
    pub bonus_rate: NumberString,
    /// TVB bonus accrued from this tier's eligible volume in the selected
    /// window, with the multiplier applied, in USDC.
    #[serde(default)]
    pub trading_vol_bonus: NumberString,
}

/// TVB bonus breakdown by invitee fee tier.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbTierBreakdown {
    /// Current bonus multiplier as a decimal ratio (e.g. `0.5` = 50%); not
    /// window-scoped.
    #[serde(default)]
    pub multiplier: NumberString,
    /// Accrued TVB bonus in the selected window, in USDC; equals the sum of
    /// `tiers[].trading_vol_bonus` (includes pending/suspended amounts).
    #[serde(default)]
    pub trading_vol_bonus: NumberString,
    /// Settlement currency (constant `USDC`).
    #[serde(default)]
    pub ccy: String,
    /// Last data update timestamp (Unix milliseconds); empty when no data is
    /// available yet.
    #[serde(default)]
    pub u_time: NumberString,
    /// One row per invitee fee tier.
    #[serde(default)]
    pub tiers: Vec<TvbTierBreakdownTier>,
}

/// Invitee row in the TVB affiliate list.
///
/// The same `uid` may repeat — one row per fee-tier segment held in the
/// window, with `level` and amounts scoped to that segment. A metric field
/// that is not visible to the caller is returned as an empty string.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbInvitee {
    /// Invitee UID.
    #[serde(default)]
    pub uid: String,
    /// Time the invite relationship was established (Unix milliseconds).
    #[serde(default)]
    pub join_time: NumberString,
    /// Invitee country / region.
    #[serde(default)]
    pub country: String,
    /// KYC verification time (Unix milliseconds); empty when not verified.
    #[serde(default)]
    pub kyc_time: NumberString,
    /// Name of the invitee's attributed invite channel. Falls back to the
    /// channel ID when the channel name is unavailable; empty when the
    /// invitee has no attributed channel. Not a fixed invite code and not
    /// the affiliate's note.
    #[serde(default)]
    pub affiliate_code: String,
    /// First trade time after the relationship was established (Unix
    /// milliseconds); empty when the invitee has not traded or the field is
    /// not visible to the caller.
    #[serde(default)]
    pub first_trade_time: NumberString,
    /// Fee-tier display name for this row's segment (e.g. `Regular User`,
    /// `VIP 1`-`VIP 9`); not the numeric `feeTier` request-filter code.
    #[serde(default)]
    pub level: String,
    /// Trading volume in the window, in USDC.
    #[serde(default)]
    pub valid_vol: NumberString,
    /// Eligible (bonus-generating) trading volume in the window, in USDC.
    #[serde(default)]
    pub eligible_vol: NumberString,
    /// Deposit in the window, in USDC; empty without deposit-view
    /// permission.
    #[serde(default)]
    pub valid_dep_amt: NumberString,
    /// Affiliate's private note on this invitee; empty when none.
    #[serde(default)]
    pub note: String,
    /// KYC status (`unknown`, `unverified`, `verified`, `video_verified`);
    /// empty when compliance info is unavailable.
    #[serde(default)]
    pub kyc_status: String,
    /// Account region (`1` = HK, `2` = EU, `3` = US).
    #[serde(default, rename = "inviteeSiteDC")]
    pub invitee_site_dc: String,
    /// First deposit time (Unix milliseconds); empty when there is no
    /// deposit or the field is not visible to the caller.
    #[serde(default)]
    pub first_deposit_time: NumberString,
    /// Withdrawal amount in the window, in USDC; empty unless the caller
    /// has both withdrawal-view and asset-view permissions.
    #[serde(default)]
    pub wd_amt: NumberString,
    /// Lower bound of the asset-range bucket, in USDC; empty without
    /// asset-view permission.
    #[serde(default)]
    pub asset_range_lower: NumberString,
    /// Upper bound of the asset-range bucket, in USDC; `-1` means the
    /// highest bucket has no upper bound. Empty without asset-view
    /// permission.
    #[serde(default)]
    pub asset_range_upper: NumberString,
    /// Fee-tier code paired with `level` for this row's segment, in the
    /// same codes as the request `feeTier` filter (`0` = Regular,
    /// `10`-`18` = VIP 1-VIP 9).
    #[serde(default)]
    pub fee_tier_level: String,
    /// Note of the invitee's attributed invite channel; empty when there is
    /// no attributed channel or the channel has no note.
    #[serde(default)]
    pub channel_note: String,
}

/// TVB invitee list payload: whole-account summary aggregates plus the
/// current page of invitee rows.
///
/// The aggregates follow the stats window, `tradeType`, and `feeTier`; they
/// are not narrowed by `inviteeSiteDC`, `uids`, `keyword`, or pagination, and
/// do not change across pages.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbInviteeList {
    /// Accrued TVB bonus in the selected window, in USDC (includes amounts
    /// still pending or suspended).
    #[serde(default)]
    pub trading_vol_bonus: NumberString,
    /// Valid trading volume in the selected window, in USDC.
    #[serde(default)]
    pub valid_vol: NumberString,
    /// Eligible (bonus-generating) trading volume in the selected window,
    /// in USDC.
    #[serde(default)]
    pub eligible_vol: NumberString,
    /// Deposits from valid invitees in the selected window, in USDC.
    #[serde(default)]
    pub valid_dep_amt: NumberString,
    /// Distinct valid invitees in the selected window.
    #[serde(default)]
    pub valid_invitee_cnt: NumberString,
    /// Distinct valid invitees whose first-ever trade fell in the selected
    /// window.
    #[serde(default)]
    pub valid_first_trader_cnt: NumberString,
    /// Distinct valid invitees who traded in the selected window.
    #[serde(default)]
    pub valid_trader_cnt: NumberString,
    /// Distinct traders who generated bonus in the selected window.
    #[serde(default)]
    pub eligible_trader_cnt: NumberString,
    /// Invitee rows for the current page.
    #[serde(default)]
    pub invitees: Vec<TvbInvitee>,
}

/// Detailed TVB metrics for one invitee.
///
/// A metric field that is not visible to the caller is returned as an empty
/// string; a visible zero remains a numeric string representing zero. No
/// per-invitee bonus is returned.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbInviteeDetail {
    /// Invitee UID.
    #[serde(default)]
    pub uid: String,
    /// Public UID of the invitee's direct inviter; empty when the inviter
    /// cannot be resolved.
    #[serde(default)]
    pub inviter_uid: String,
    /// Time the invite relationship with this affiliate was established
    /// (Unix milliseconds).
    #[serde(default)]
    pub join_time: NumberString,
    /// Invitee country / region.
    #[serde(default)]
    pub country: String,
    /// KYC status (`unknown`, `unverified`, `verified`, `video_verified`);
    /// empty when compliance info is unavailable.
    #[serde(default)]
    pub kyc_status: String,
    /// KYC verification time (Unix milliseconds); empty when not verified.
    #[serde(default)]
    pub kyc_time: NumberString,
    /// Name of the invitee's attributed invite channel. Falls back to the
    /// channel ID when the channel name is unavailable; empty when the
    /// invitee has no attributed channel. Not a fixed invite code and not
    /// the affiliate's note.
    #[serde(default)]
    pub affiliate_code: String,
    /// Affiliate's private note on this invitee; empty when none.
    #[serde(default)]
    pub note: String,
    /// First trade time after the relationship was established (Unix
    /// milliseconds); empty when the invitee has not traded or the field is
    /// not visible to the caller.
    #[serde(default)]
    pub first_trade_time: NumberString,
    /// Fee-tier display name (e.g. `Regular User`, `VIP 1`-`VIP 9`),
    /// resolved from cumulative TVB data; `Regular User` when there is no
    /// TVB data for the invitee.
    #[serde(default)]
    pub level: String,
    /// Total trading volume, in USDC.
    #[serde(default)]
    pub valid_vol: NumberString,
    /// Eligible (bonus-generating) trading volume, in USDC.
    #[serde(default)]
    pub eligible_vol: NumberString,
    /// Total deposit, in USDC; empty without deposit-view permission.
    #[serde(default)]
    pub valid_dep_amt: NumberString,
    /// Account region (`1` = HK, `2` = EU, `3` = US).
    #[serde(default, rename = "inviteeSiteDC")]
    pub invitee_site_dc: String,
    /// First deposit time (Unix milliseconds); empty when there is no
    /// deposit or the field is not visible to the caller.
    #[serde(default)]
    pub first_deposit_time: NumberString,
    /// Total withdrawal amount, in USDC; empty unless the caller has both
    /// withdrawal-view and asset-view permissions.
    #[serde(default)]
    pub wd_amt: NumberString,
    /// Lower bound of the asset-range bucket, in USDC; empty without
    /// asset-view permission.
    #[serde(default)]
    pub asset_range_lower: NumberString,
    /// Upper bound of the asset-range bucket, in USDC; `-1` means the
    /// highest bucket has no upper bound. Empty without asset-view
    /// permission.
    #[serde(default)]
    pub asset_range_upper: NumberString,
    /// Fee-tier code paired with `level` (`0` = Regular, `10`-`18` =
    /// VIP 1-VIP 9).
    #[serde(default)]
    pub fee_tier_level: String,
    /// Note of the invitee's attributed invite channel; empty when there is
    /// no attributed channel or the channel has no note.
    #[serde(default)]
    pub channel_note: String,
}

/// TVB affiliate invitation link.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct TvbLink {
    /// Channel ID.
    #[serde(default)]
    pub channel_id: String,
    /// Link display name.
    #[serde(default)]
    pub channel_name: String,
    /// Link status (`normal` or `abnormal`).
    #[serde(default)]
    pub link_status: String,
    /// Shareable invitation URL.
    #[serde(default)]
    pub join_link: String,
    /// User-defined note on the link; empty when none.
    #[serde(default)]
    pub note: String,
    /// Distinct valid invitees attributed to this link.
    #[serde(default)]
    pub valid_invitee_cnt: NumberString,
    /// Distinct valid traders on this link.
    #[serde(default)]
    pub valid_trader_cnt: NumberString,
    /// Distinct eligible (bonus-generating) traders on this link.
    #[serde(default)]
    pub eligible_trader_cnt: NumberString,
    /// Valid trading volume on this link, in USDC.
    #[serde(default)]
    pub valid_vol: NumberString,
    /// Eligible (bonus-generating) trading volume on this link, in USDC.
    #[serde(default)]
    pub eligible_vol: NumberString,
    /// Accrued TVB bonus from this link, in USDC.
    #[serde(default)]
    pub trading_vol_bonus: NumberString,
    /// Link creation time (Unix milliseconds); empty when unavailable.
    #[serde(default)]
    pub c_time: NumberString,
}
