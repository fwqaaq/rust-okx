//! Global Liquidity Program (GLP) endpoints (`/api/v5/users/glp/*` and `/api/v5/users/glp-c/*`).

mod api;
mod endpoints;
mod requests;
mod responses;

pub use api::*;
pub use requests::*;
pub use responses::*;

#[cfg(test)]
mod tests;
