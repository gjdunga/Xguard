//! X API pay-per-use prices, stored in micro-dollars (1 USD = 1_000_000).
//! Check the Developer Console for current rates.

pub const MICROS_PER_USD: i64 = 1_000_000;

pub const SEND_DM: i64 = 15_000; // $0.015 per request
pub const READ_DM_EVENT: i64 = 10_000; // $0.010 per event returned
pub const READ_USER: i64 = 10_000; // $0.010 per profile returned
pub const BLOCK_USER: i64 = 15_000; // $0.015 per request
pub const DELETE_DM: i64 = 10_000; // $0.010 per request

/// Format micro-dollars as "$1.23".
pub fn format_usd(micros: i64) -> String {
    format!("${:.2}", micros as f64 / MICROS_PER_USD as f64)
}
