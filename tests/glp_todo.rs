//! GLP API coverage annotations.

#[test]
#[ignore = "requires an enrolled GLP market-maker account"]
fn glp_endpoints_todo() {
    // API: GET /api/v5/users/glp/todayperformance
    // API: GET /api/v5/users/glp/historicalperformance
    // API: GET /api/v5/users/glp/v2/overview
    // API: GET /api/v5/users/glp/v2/details
    // API: GET /api/v5/users/glp/v2/history/performance
    // API: GET /api/v5/users/glp-c/instruments
    // API: POST /api/v5/users/glp-c/enroll-instruments
    // API: GET /api/v5/users/glp-c/enroll/stats
    // API: GET /api/v5/users/glp-c/quote-assessment/minute
    // API: GET /api/v5/users/glp-c/quote-assessment/hour/instrument
    // API: GET /api/v5/users/glp-c/quote-assessment/hour/summary
    // STATUS: TODO — requires an authenticated GLP-enrolled account with assessment history.
    todo!("exercise GLP endpoints when a GLP-enrolled test account is available");
}
