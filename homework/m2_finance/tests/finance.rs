//! Checks for the Module 2 homework. Run them from the repo folder:
//!
//!     cargo test -p m2_finance
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The homework file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished calculator prints, in order.
const EXPECTED: [&str; 12] = [
    "======= FINANCE CALCULATOR ========",
    "Savings: 1000.00 at 5.0% for 10 years",
    "  balance after 10 years    1628.89",
    "  interest earned            628.89",
    "Loan: 200000.00 at 6.0% for 30 years",
    "  monthly payment           1199.10",
    "  total paid              431676.38",
    "  total interest          231676.38",
    "Bank account, in cents (u32): 50000",
    "  withdraw 20000: Some(30000)",
    "  withdraw 80000: None",
    "  deposit u32::MAX: None",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_m2_finance"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks that the program prints the expected line that starts with `start`.
fn expect_row(start: &str, hint: &str) {
    let want = EXPECTED
        .iter()
        .find(|line| line.starts_with(start))
        .expect("a line from the list above");
    let stdout = run();
    let got = stdout
        .lines()
        .find(|line| line.starts_with(start))
        .unwrap_or("(no such line)");
    assert_eq!(got, *want, "\nThis line should be: {want}\n{hint}\n");
}

/// The source code with every comment taken out, and no spaces or line breaks.
fn code() -> String {
    SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<String>()
        .split_whitespace()
        .collect()
}

#[test]
fn compound_interest() {
    expect_row(
        "  balance after",
        "Compound interest: principal * (1.0 + rate).powi(years as i32)",
    );
    assert!(
        code().contains(".powi("),
        "\nGrow the money once a year for every year:  (1.0 + rate).powi(years as i32)\n"
    );
}

#[test]
fn interest_earned() {
    expect_row(
        "  interest earned",
        "The interest is what the savings grew by: the balance after 10 years, minus SAVINGS.",
    );
    assert!(
        !code().contains("628.89"),
        "\nLet Rust work it out. Don't type the answer.\n"
    );
}

#[test]
fn loan_monthly_payment() {
    expect_row(
        "  monthly payment",
        "r = yearly_rate / 12.0, n = years * 12, g = (1.0 + r).powi(n as i32), payment = principal * r * g / (g - 1.0)",
    );
}

#[test]
fn total_paid_and_interest() {
    expect_row(
        "  total paid",
        "The payment, times the number of months (360). Cast the months to f64 first.",
    );
    expect_row("  total interest", "The total paid, minus the loan.");
    assert!(
        !code().contains("431676") && !code().contains("231676"),
        "\nLet Rust work it out. Don't type the answers.\n"
    );
}

#[test]
fn bank_account_with_checked_ops() {
    for start in [
        "Bank account",
        "  withdraw 20000",
        "  withdraw 80000",
        "  deposit u32::MAX",
    ] {
        expect_row(
            start,
            "A u32 balance of 50000 cents. checked_sub and checked_add give Some(answer) or None: print them with {:?}",
        );
    }
    let code = code();
    assert!(
        code.contains("u32=50_000") || code.contains("u32=50000") || code.contains("50_000u32"),
        "\nThe balance is a whole number of cents, in a u32:  let balance: u32 = 50_000;\n"
    );
    assert!(
        code.contains("checked_sub(") && code.contains("checked_add("),
        "\nUse checked_sub for the withdrawals and checked_add for the deposit.\n"
    );
}

#[test]
fn prints_twelve_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
