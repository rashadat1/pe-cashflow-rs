pub struct FundParams {
    pub rc_1: f64,
    pub rc_2: f64,
    pub rc_fin: f64,
    pub commitment: f64,
    pub fund_life: u32,
    pub bow_factor: f64,
    pub growth_rate: f64,
    pub yield_rate: f64,
}
pub struct CashFlow {
    pub contribution: f64,
    pub distribution: f64,
    pub net_asset_value: f64,
}
