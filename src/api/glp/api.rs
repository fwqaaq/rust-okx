use crate::client::OkxClient;
use crate::error::Error;
use crate::model::EmptyRequest;
use crate::transport::Transport;

use super::endpoints::*;
use super::requests::*;
use super::responses::*;

/// Accessor for authenticated Global Liquidity Program (GLP) endpoints.
///
/// Obtain one via [`OkxClient::glp`](crate::OkxClient::glp).
pub struct Glp<'a, T> {
    client: &'a OkxClient<T>,
}

impl<'a, T: Transport> Glp<'a, T> {
    pub(crate) fn new(client: &'a OkxClient<T>) -> Self {
        Self { client }
    }

    /// Retrieve active GLP-A / GLP-B enrollments, tiers, requirements, and week-to-date performance.
    ///
    /// `GET /api/v5/users/glp/v2/overview`. Authenticated.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_v2_overview(&self) -> Result<Vec<GlpV2Overview>, Error> {
        self.client
            .get(GLP_V2_OVERVIEW, &EmptyRequest {}, true)
            .await
    }

    /// Retrieve daily and week-to-date GLP-A / GLP-B performance for a product and trading side.
    ///
    /// `GET /api/v5/users/glp/v2/details`. Authenticated.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_v2_details(
        &self,
        request: &GlpV2DetailsRequest<'_>,
    ) -> Result<Vec<GlpV2Details>, Error> {
        self.client.get(GLP_V2_DETAILS, request, true).await
    }

    /// Retrieve weekly GLP-A / GLP-B assessment results, tier outcomes, and performance.
    ///
    /// `GET /api/v5/users/glp/v2/history/performance`. Authenticated.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_v2_performance_history(
        &self,
        request: &GlpV2PerformanceHistoryRequest<'_>,
    ) -> Result<Vec<GlpV2PerformanceHistory>, Error> {
        self.client
            .get(GLP_V2_PERFORMANCE_HISTORY, request, true)
            .await
    }

    /// Retrieve the current day and month-to-date GLP performance snapshot.
    ///
    /// `GET /api/v5/users/glp/todayperformance`. Authenticated.
    ///
    /// Deprecated by OKX (covers assessments before September 2026; use the GLP v2
    /// endpoints for current weekly assessments).
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_today_performance(&self) -> Result<Vec<GlpTodayPerformance>, Error> {
        self.client
            .get(GLP_TODAY_PERFORMANCE, &EmptyRequest {}, true)
            .await
    }

    /// Retrieve daily historical GLP performance for a single program.
    ///
    /// `GET /api/v5/users/glp/historicalperformance`. Authenticated.
    ///
    /// Deprecated by OKX (covers assessments before September 2026; use the GLP v2
    /// endpoints for current weekly assessments).
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_historical_performance(
        &self,
        request: &GlpHistoricalPerformanceRequest<'_>,
    ) -> Result<Vec<GlpHistoricalPerformance>, Error> {
        self.client
            .get(GLP_HISTORICAL_PERFORMANCE, request, true)
            .await
    }

    /// Retrieve GLP-C eligible instruments for the current account with registration counts and qualification requirements (Beta).
    ///
    /// `GET /api/v5/users/glp-c/instruments`. Authenticated.
    ///
    /// Beta endpoint: available only to accounts whitelisted for GLP-C.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_c_eligible_instruments(
        &self,
        request: &GlpCEligibleInstrumentsRequest<'_>,
    ) -> Result<GlpCEligibleInstruments, Error> {
        self.client.get(GLP_C_INSTRUMENTS, request, true).await
    }

    /// Enroll one or more instruments in GLP-C (Beta).
    ///
    /// `POST /api/v5/users/glp-c/enroll-instruments`. Authenticated.
    ///
    /// Beta endpoint: available only to accounts whitelisted for GLP-C.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn enroll_c_instruments(
        &self,
        request: &GlpCEnrollInstrumentsRequest<'_>,
    ) -> Result<GlpCEnrollInstrumentsResult, Error> {
        self.client
            .post(GLP_C_ENROLL_INSTRUMENTS, request, true)
            .await
    }

    /// Retrieve total, registered, and open-for-registration GLP-C instrument counts (Beta).
    ///
    /// `GET /api/v5/users/glp-c/enroll/stats`. Authenticated.
    ///
    /// Beta endpoint: available only to accounts whitelisted for GLP-C.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_c_enrollment_stats(
        &self,
        request: &GlpCEnrollmentStatsRequest<'_>,
    ) -> Result<GlpCEnrollmentStats, Error> {
        self.client.get(GLP_C_ENROLL_STATS, request, true).await
    }

    /// Retrieve minute-level GLP-C quote assessment results for one instrument (Beta).
    ///
    /// `GET /api/v5/users/glp-c/quote-assessment/minute`. Authenticated.
    ///
    /// Beta endpoint: available only to accounts whitelisted for GLP-C.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_c_minute_assessment(
        &self,
        request: &GlpCMinuteAssessmentRequest<'_>,
    ) -> Result<Vec<GlpCMinuteAssessment>, Error> {
        self.client
            .get(GLP_C_QUOTE_ASSESSMENT_MINUTE, request, true)
            .await
    }

    /// Retrieve hourly GLP-C quote assessment results for one instrument (Beta).
    ///
    /// `GET /api/v5/users/glp-c/quote-assessment/hour/instrument`. Authenticated.
    ///
    /// Beta endpoint: available only to accounts whitelisted for GLP-C.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_c_hourly_instrument_assessment(
        &self,
        request: &GlpCHourlyInstrumentAssessmentRequest<'_>,
    ) -> Result<Vec<GlpCHourlyInstrumentAssessment>, Error> {
        self.client
            .get(GLP_C_QUOTE_ASSESSMENT_HOUR_INSTRUMENT, request, true)
            .await
    }

    /// Retrieve hourly GLP-C qualified instrument counts and calculated GLP-C tier summary (Beta).
    ///
    /// `GET /api/v5/users/glp-c/quote-assessment/hour/summary`. Authenticated.
    ///
    /// Beta endpoint: available only to accounts whitelisted for GLP-C.
    ///
    /// # Errors
    ///
    /// Returns an error for missing credentials, transport/decode failures, or an OKX error.
    pub async fn get_c_hourly_assessment_summary(
        &self,
        request: &GlpCHourlyAssessmentSummaryRequest<'_>,
    ) -> Result<Vec<GlpCHourlyAssessmentSummary>, Error> {
        self.client
            .get(GLP_C_QUOTE_ASSESSMENT_HOUR_SUMMARY, request, true)
            .await
    }
}
