use crate::types::{CashFlow, FundParams};

pub fn simulate_takahashi_alexander(fund_params: FundParams) -> Vec<CashFlow> {
    let mut res: Vec<CashFlow> = Vec::new();
    let mut paid_in_capital: f64 = 0.0;
    res.push(CashFlow {
        contribution: 0.0,
        distribution: 0.0,
        net_asset_value: 0.0,
    });
    for t in 1..=fund_params.fund_life {
        let rate_contribution = match t {
            1 => fund_params.rc_1,
            2 => fund_params.rc_2,
            _ => fund_params.rc_fin,
        };
        let contribution_t = rate_contribution * (fund_params.commitment - paid_in_capital);
        paid_in_capital += contribution_t;

        let distribution_rate = fund_params
            .yield_rate
            .max((t as f64 / fund_params.fund_life as f64).powf(fund_params.bow_factor));
        let distribution_t = distribution_rate
            * (res[res.len() - 1].net_asset_value * (1.0 + fund_params.growth_rate));

        let net_asset_value_t =
            res[res.len() - 1].net_asset_value * (1.0 + fund_params.growth_rate) - distribution_t
                + contribution_t;
        res.push(CashFlow {
            contribution: contribution_t,
            distribution: distribution_t,
            net_asset_value: net_asset_value_t,
        });
    }
    res
}
