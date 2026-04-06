use std::env;

use pecunia::{CashFlow, FundParamsMonteCarlo, simulate_naive_monte_carlo};
use rayon::iter::IntoParallelIterator;
use rayon::prelude::*;

enum SortField {
    Nav,
    Contribution,
    Distribution,
}
fn main() {
    let fund_params = FundParamsMonteCarlo {
        rc_1_mean: 0.26,
        rc_1_std: 0.05,
        rc_2_mean: 0.30,
        rc_2_std: 0.05,
        rc_fin_mean: 0.27,
        rc_fin_std: 0.05,
        bow_factor_mean: 2.0,
        bow_factor_std: 0.3,
        commitment: 10_000_000.0,
        fund_life: 12,
        growth_rate_mean: 0.109,
        growth_rate_std: 0.07,
        yield_rate: 0.0,
    };
    let args: Vec<String> = env::args().collect();
    // usize is unsigned so this would fail if negative is passed in
    let n_simulations: usize = env::args()
        .nth(1)
        .map(|s| {
            s.parse::<usize>()
                .expect("n_simulations must be a positive integer")
        })
        .unwrap_or(10_000);
    let results: Vec<Vec<CashFlow>> = (0..n_simulations as usize)
        .into_par_iter()
        .map(|_| simulate_naive_monte_carlo(fund_params.clone()))
        .collect();

    let fund_life = fund_params.fund_life;
    let (nav_10, nav_50, nav_90) = get_percentiles(&results, fund_life, SortField::Nav);
    let (distr_10, distr_50, distr_90) =
        get_percentiles(&results, fund_life, SortField::Distribution);
    let (contr_10, contr_50, contr_90) =
        get_percentiles(&results, fund_life, SortField::Contribution);

    // NAV percentiles
    println!("\n--- NAV Percentiles ---");
    println!(
        "{:>4} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15}",
        "Year",
        "C p10",
        "D p10",
        "NAV p10",
        "C p50",
        "D p50",
        "NAV p50",
        "C p90",
        "D p90",
        "NAV p90"
    );
    println!("{}", "-".repeat(100));
    for i in 0..nav_10.len() {
        println!(
            "{:>4} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0}",
            i,
            nav_10[i].contribution,
            nav_10[i].distribution,
            nav_10[i].net_asset_value,
            nav_50[i].contribution,
            nav_50[i].distribution,
            nav_50[i].net_asset_value,
            nav_90[i].contribution,
            nav_90[i].distribution,
            nav_90[i].net_asset_value,
        );
    }

    // Distribution percentiles
    println!("\n--- Distribution Percentiles ---");
    println!(
        "{:>4} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15}",
        "Year",
        "C p10",
        "D p10",
        "NAV p10",
        "C p50",
        "D p50",
        "NAV p50",
        "C p90",
        "D p90",
        "NAV p90"
    );
    println!("{}", "-".repeat(100));
    for i in 0..distr_10.len() {
        println!(
            "{:>4} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0}",
            i,
            distr_10[i].contribution,
            distr_10[i].distribution,
            distr_10[i].net_asset_value,
            distr_50[i].contribution,
            distr_50[i].distribution,
            distr_50[i].net_asset_value,
            distr_90[i].contribution,
            distr_90[i].distribution,
            distr_90[i].net_asset_value,
        );
    }

    // Contribution percentiles
    println!("\n--- Contribution Percentiles ---");
    println!(
        "{:>4} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15} {:>15}",
        "Year",
        "C p10",
        "D p10",
        "NAV p10",
        "C p50",
        "D p50",
        "NAV p50",
        "C p90",
        "D p90",
        "NAV p90"
    );
    println!("{}", "-".repeat(100));
    for i in 0..contr_10.len() {
        println!(
            "{:>4} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0} {:>15.0}",
            i,
            contr_10[i].contribution,
            contr_10[i].distribution,
            contr_10[i].net_asset_value,
            contr_50[i].contribution,
            contr_50[i].distribution,
            contr_50[i].net_asset_value,
            contr_90[i].contribution,
            contr_90[i].distribution,
            contr_90[i].net_asset_value,
        );
    }
}
fn get_percentiles(
    data: &Vec<Vec<CashFlow>>,
    fund_life: u32,
    order_by_field: SortField,
) -> (Vec<&CashFlow>, Vec<&CashFlow>, Vec<&CashFlow>) {
    let mut p10: Vec<&CashFlow> = Vec::new();
    let mut p50: Vec<&CashFlow> = Vec::new();
    let mut p90: Vec<&CashFlow> = Vec::new();

    for t in 0..=fund_life {
        let mut cashflows_at_t: Vec<&CashFlow> = data.iter().map(|sim| &sim[t as usize]).collect();

        match order_by_field {
            SortField::Nav => {
                cashflows_at_t
                    .sort_by(|a, b| a.net_asset_value.partial_cmp(&b.net_asset_value).unwrap());
            }
            SortField::Contribution => {
                cashflows_at_t.sort_by(|a, b| a.contribution.partial_cmp(&b.contribution).unwrap());
            }
            SortField::Distribution => {
                cashflows_at_t.sort_by(|a, b| a.distribution.partial_cmp(&b.distribution).unwrap());
            }
        }
        let n = cashflows_at_t.len();
        p10.push(cashflows_at_t[(n as f64 * 0.10) as usize]);
        p50.push(cashflows_at_t[(n as f64 * 0.50) as usize]);
        p90.push(cashflows_at_t[(n as f64 * 0.90) as usize]);
    }

    return (p10, p50, p90);
}
