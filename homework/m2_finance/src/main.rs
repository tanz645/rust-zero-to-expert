//! Module 2 homework · Personal finance calculator
//! Read README.md for the spec. Check your work with:  cargo test -p m2_finance

const SAVINGS: f64 = 1_000.0;
const SAVINGS_RATE: f64 = 0.05;
const SAVINGS_YEARS: u32 = 10;

const LOAN: f64 = 200_000.0;
const LOAN_RATE: f64 = 0.06;
const LOAN_YEARS: u32 = 30;

/// What `principal` grows to when it earns `rate` (0.05 is 5%) once a year, for `years` years,
/// and the interest stays in the account to earn more.
///
/// 1 · For now this is *simple* interest: only the first deposit earns interest. Make it compound.
fn compound(principal: f64, rate: f64, years: u32) -> f64 {
    principal + principal * rate * years as f64
}

/// The monthly payment of a loan of `principal`, at a yearly `rate`, paid back over `years` years.
///
/// 2 · For now: the loan plus simple interest, split over the months. Use the formula in the README.
fn monthly_payment(principal: f64, yearly_rate: f64, years: u32) -> f64 {
    principal * (1.0 + yearly_rate * years as f64) / (years * 12) as f64
}

fn main() {
    println!("{:=^35}", " FINANCE CALCULATOR ");

    let after = compound(SAVINGS, SAVINGS_RATE, SAVINGS_YEARS);
    println!(
        "Savings: {SAVINGS:.2} at {:.1}% for {SAVINGS_YEARS} years",
        SAVINGS_RATE * 100.0
    );
    println!("  {:22}{after:>11.2}", "balance after 10 years");
    // 3 · The interest earned: see the README.

    let payment = monthly_payment(LOAN, LOAN_RATE, LOAN_YEARS);
    println!(
        "Loan: {LOAN:.2} at {:.1}% for {LOAN_YEARS} years",
        LOAN_RATE * 100.0
    );
    println!("  {:22}{payment:>11.2}", "monthly payment");
    // 4 · The total paid and the total interest: see the README.

    // 5 · The bank account, in cents: see the README.
}
