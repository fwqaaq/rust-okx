//! Typed request/response models and endpoint methods, grouped by OKX API area.
//!
//! Each submodule exposes an accessor type (e.g. [`market::Market`]) reachable
//! from the [`OkxClient`](crate::OkxClient), plus the request and response
//! models for that area.

pub mod account;
pub mod affiliate;
pub mod convert;
pub mod copy_trading;
pub mod fiat;
pub mod finance;
pub mod funding;
pub mod glp;
pub mod market;
pub mod public_data;
pub mod rfq;
pub mod spread;
pub mod status;
pub mod sub_account;
pub mod support;
pub mod trade;
pub mod trading_bot;
pub mod trading_data;
