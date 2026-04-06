use rand_distr::{Beta, Distribution, LogNormal, Normal};

use crate::{CashFlow, types::FundParamsMonteCarlo};

pub fn simulate_naive_monte_carlo(fund_params: FundParamsMonteCarlo) -> Vec<CashFlow> {
    let growth_rate_distr =
        Normal::new(fund_params.growth_rate_mean, fund_params.growth_rate_std).unwrap();

    let (alpha_rc1, beta_rc_1) =
        get_beta_distr_params(fund_params.rc_1_mean, fund_params.rc_1_std.powi(2));
    let (alpha_rc2, beta_rc_2) =
        get_beta_distr_params(fund_params.rc_2_mean, fund_params.rc_2_std.powi(2));
    let (alpha_rcfin, beta_rcfin) =
        get_beta_distr_params(fund_params.rc_fin_mean, fund_params.rc_fin_std.powi(2));
    let rc_1_distr = Beta::new(alpha_rc1, beta_rc_1).unwrap();
    let rc_2_distr = Beta::new(alpha_rc2, beta_rc_2).unwrap();
    let rc_fin_distr = Beta::new(alpha_rcfin, beta_rcfin).unwrap();

    let bow_distr =
        LogNormal::new(fund_params.bow_factor_mean, fund_params.bow_factor_std).unwrap();
    let mut rng = rand::rng();
    let rc_1 = rc_1_distr.sample(&mut rng);
    let rc_2 = rc_2_distr.sample(&mut rng);
    let rc_fin = rc_fin_distr.sample(&mut rng);
    let bow_factor = bow_distr.sample(&mut rng);

    let mut paid_in_capital: f64 = 0.0;
    let mut res: Vec<CashFlow> = Vec::new();
    res.push(CashFlow {
        contribution: 0.0,
        distribution: 0.0,
        net_asset_value: 0.0,
    });
    for t in 1..=fund_params.fund_life {
        let growth_rate_t = growth_rate_distr.sample(&mut rng);
        let rate_contribution = match t {
            1 => rc_1,
            2 => rc_2,
            _ => rc_fin,
        };
        let contribution_t = rate_contribution * (fund_params.commitment - paid_in_capital);
        paid_in_capital += contribution_t;

        let distribution_rate = fund_params
            .yield_rate
            .max((t as f64 / fund_params.fund_life as f64).powf(bow_factor));
        let distribution_t =
            distribution_rate * (res[res.len() - 1].net_asset_value * (1.0 + growth_rate_t));

        let net_asset_value_t = res[res.len() - 1].net_asset_value * (1.0 + growth_rate_t)
            - distribution_t
            + contribution_t;

        res.push(CashFlow {
            contribution: contribution_t,
            distribution: distribution_t,
            net_asset_value: net_asset_value_t,
        });
    }
    res
}
fn get_beta_distr_params(mean: f64, variance: f64) -> (f64, f64) {
    let alpha = (mean.powi(2) / variance) * (1.0 - mean) - mean;
    let beta = (alpha - alpha * mean) / mean;
    (alpha, beta)
}
