mod models;
mod types;

pub use models::naive_monte_carlo::simulate_naive_monte_carlo;
pub use models::takahashi_alexander::simulate_takahashi_alexander;

pub use types::{CashFlow, FundParams, FundParamsMonteCarlo};
