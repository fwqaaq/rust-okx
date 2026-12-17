use crate::client::OkxClient;
use crate::error::Error;
use crate::model::Page;
use crate::transport::Transport;

use super::endpoints::*;
use super::requests::*;
use super::responses::*;

/// Accessor for authenticated Affiliate endpoints.
///
/// Obtain one via [`OkxClient::affiliate`](crate::OkxClient::affiliate).
pub struct Affiliate<'a, T> {
    client: &'a OkxClient<T>,
}

impl<'a, T: Transport> Affiliate<'a, T> {
    pub(crate) fn new(client: &'a OkxClient<T>) -> Self {
        Self { client }
    }

    /// Retrieve aggregate CPS affiliate performance.
    ///
    /// `GET /api/v5/affiliate/performance/summary`. Authenticated.
    /// Unknown query parameters are rejected; `begin`/`end` must be supplied
    /// together and only with `periodType=custom` or `periodType` omitted.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_performance_summary(
        &self,
        request: &PerformanceSummaryRequest,
    ) -> Result<Vec<AffiliatePerformanceSummary>, Error> {
        self.client.get(PERFORMANCE_SUMMARY, request, true).await
    }

    /// Retrieve detailed CPS metrics for one invitee.
    ///
    /// `GET /api/v5/affiliate/invitee/detail`. Authenticated.
    /// Unknown query parameters are rejected.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_invitee_detail(
        &self,
        request: &InviteeDetailRequest,
    ) -> Result<Vec<InviteeDetail>, Error> {
        self.client.get(INVITEE_DETAIL, request, true).await
    }

    /// Retrieve a paginated CPS invitee list.
    ///
    /// `GET /api/v5/affiliate/invitee/list`. Authenticated.
    /// Unknown query parameters are rejected (the former `keyword`
    /// parameter was removed on 2026-12-07; use `uid`); `begin`/`end` must
    /// be supplied together and only with `periodType=custom` or
    /// `periodType` omitted. `limit` defaults to `100`, maximum `1000`.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_invitees(
        &self,
        request: &InviteeListRequest,
    ) -> Result<Page<Vec<Invitee>>, Error> {
        self.client.get_page(INVITEE_LIST, request, true).await
    }

    /// Check whether a UID is currently your direct invitee (CPS).
    ///
    /// `GET /api/v5/affiliate/invitee/relation`. Authenticated.
    /// Real-time check of the current, valid direct invite relationship
    /// only; no invitee metrics are returned. Not subject to the
    /// unknown-parameter or incentive-model checks of the other Affiliate
    /// endpoints.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_invitee_relation(
        &self,
        request: &InviteeRelationRequest,
    ) -> Result<Vec<InviteeRelation>, Error> {
        self.client.get(INVITEE_RELATION, request, true).await
    }

    /// Retrieve paginated CPS affiliate invitation links.
    ///
    /// `GET /api/v5/affiliate/link/list`. Authenticated.
    /// Unknown query parameters are rejected.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_links(
        &self,
        request: &LinkListRequest,
    ) -> Result<Page<Vec<AffiliateLink>>, Error> {
        self.client.get_page(LINK_LIST, request, true).await
    }

    /// Retrieve paginated co-inviter links.
    ///
    /// `GET /api/v5/affiliate/co-inviter/list`. Authenticated.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_co_inviter_links(
        &self,
        request: &CoInviterListRequest,
    ) -> Result<Page<Vec<CoInviterLink>>, Error> {
        self.client.get_page(CO_INVITER_LIST, request, true).await
    }

    /// Retrieve paginated sub-affiliate accounts.
    ///
    /// `GET /api/v5/affiliate/sub-affiliate/list`. Authenticated.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_sub_affiliates(
        &self,
        request: &SubAffiliateListRequest,
    ) -> Result<Page<Vec<SubAffiliate>>, Error> {
        self.client
            .get_page(SUB_AFFILIATE_LIST, request, true)
            .await
    }
    /// Retrieve aggregate TVB affiliate performance.
    ///
    /// `GET /api/v5/affiliate/tvb/performance/summary`. Authenticated.
    /// Unknown query parameters are rejected; `begin`/`end` must be supplied
    /// together and only with `periodType=custom` or `periodType` omitted.
    /// Metric fields not visible to the caller come back as empty strings.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_tvb_performance_summary(
        &self,
        request: &TvbPerformanceSummaryRequest,
    ) -> Result<Vec<TvbPerformanceSummary>, Error> {
        self.client
            .get(TVB_PERFORMANCE_SUMMARY, request, true)
            .await
    }

    /// Retrieve the TVB bonus breakdown by invitee fee tier.
    ///
    /// `GET /api/v5/affiliate/tvb/tier-breakdown`. Authenticated.
    /// Unknown query parameters are rejected; `begin`/`end` must be supplied
    /// together and only with `periodType=custom` or `periodType` omitted.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_tvb_tier_breakdown(
        &self,
        request: &TvbTierBreakdownRequest,
    ) -> Result<Vec<TvbTierBreakdown>, Error> {
        self.client.get(TVB_TIER_BREAKDOWN, request, true).await
    }

    /// Retrieve a paginated TVB invitee list with summary aggregates.
    ///
    /// `GET /api/v5/affiliate/tvb/invitee/list`. Authenticated.
    /// The single data element carries whole-account aggregates plus the
    /// current page of invitee rows; `totalPage` is at the response top
    /// level. Unknown query parameters are rejected, and explicitly supplied
    /// empty, non-numeric, or non-positive `page`/`limit` values are
    /// rejected (`limit` defaults to `100`, maximum `1000`).
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_tvb_invitees(
        &self,
        request: &TvbInviteeListRequest,
    ) -> Result<Page<Vec<TvbInviteeList>>, Error> {
        self.client.get_page(TVB_INVITEE_LIST, request, true).await
    }

    /// Retrieve detailed TVB metrics for one invitee.
    ///
    /// `GET /api/v5/affiliate/tvb/invitee/detail`. Authenticated.
    /// Query parameters other than `uid` are rejected; a well-formed UID
    /// that is not a viewable invitee returns an OKX business error with
    /// empty data.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_tvb_invitee_detail(
        &self,
        request: &TvbInviteeDetailRequest,
    ) -> Result<Vec<TvbInviteeDetail>, Error> {
        self.client.get(TVB_INVITEE_DETAIL, request, true).await
    }

    /// Check whether a UID is currently your direct invitee (TVB).
    ///
    /// `GET /api/v5/affiliate/tvb/invitee/relation`. Authenticated.
    /// Returns the same relation as the CPS endpoint; not subject to the
    /// unknown-parameter or incentive-model checks of the other Affiliate
    /// endpoints.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_tvb_invitee_relation(
        &self,
        request: &InviteeRelationRequest,
    ) -> Result<Vec<InviteeRelation>, Error> {
        self.client.get(TVB_INVITEE_RELATION, request, true).await
    }

    /// Retrieve paginated TVB affiliate invitation links.
    ///
    /// `GET /api/v5/affiliate/tvb/link/list`. Authenticated.
    /// Unknown query parameters are rejected; `begin`/`end` must be supplied
    /// together and only with `periodType=custom` or `periodType` omitted.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_tvb_links(
        &self,
        request: &TvbLinkListRequest,
    ) -> Result<Page<Vec<TvbLink>>, Error> {
        self.client.get_page(TVB_LINK_LIST, request, true).await
    }
}
