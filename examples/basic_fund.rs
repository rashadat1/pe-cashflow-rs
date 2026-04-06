use pecunia::{FundParams, simulate_takahashi_alexander};

fn main() {
    let fund_params = FundParams {
        commitment: 10_000_000.0,
        fund_life: 12,
        rc_1: 0.25,
        rc_2: 0.333,
        rc_fin: 0.50,
        yield_rate: 0.0,
        bow_factor: 2.5,
        growth_rate: 0.13,
    };

    let flows = simulate_takahashi_alexander(fund_params);
    println!(
        "{:>4} {:>15} {:>15} {:>15}",
        "Year", "Contribution", "Distribution", "NAV"
    );
    println!("{}", "-".repeat(52));

    for i in 1..=flows.len() - 1 {
        println!(
            "{:>4} {:>15.0} {:>15.0} {:>15.0}",
            i, flows[i].contribution, flows[i].distribution, flows[i].net_asset_value
        );
    }
}
