//! Checks for the Module 1 homework. Run them from the repo folder:
//!
//!     cargo test -p m1_invoice
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The homework file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line of the finished invoice, in order (standard output).
const INVOICE: [&str; 11] = [
    "=========== INVOICE ============",
    "Website design           1200.00",
    "Logo                      350.00",
    "Hosting (12 months)       119.88",
    "Domain name                14.99",
    "Support (3 hours)         225.00",
    "--------------------------------",
    "Subtotal                 1909.87",
    "Tax 8%                    152.79",
    "Total                    2062.66",
    "========== Thank you! ==========",
];

/// The debug dump of the five items (standard error).
const DUMP: &str = r#"Item {
    name: "Website design",
    price: 1200.0,
}
Item {
    name: "Logo",
    price: 350.0,
}
Item {
    name: "Hosting (12 months)",
    price: 119.88,
}
Item {
    name: "Domain name",
    price: 14.99,
}
Item {
    name: "Support (3 hours)",
    price: 225.0,
}
"#;

/// Runs the program and returns what it printed: (standard output, standard error).
fn run() -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_m1_invoice"))
        .output()
        .expect("could not run the program");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Checks that line `n` (counting from 1) of the invoice is exactly what it should be.
fn expect_line(n: usize, hint: &str) {
    let want = INVOICE[n - 1];
    let (stdout, _) = run();
    let got = stdout.lines().nth(n - 1).unwrap_or("(nothing)");
    assert_eq!(got, want, "\nLine {n} should be: {want}\n{hint}\n");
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
fn banner_and_thank_you() {
    expect_line(1, "32 wide, centered, with = as the fill:  {:=^32}");
    expect_line(11, "Centered like the banner, with = as the fill.");
}

#[test]
fn rows_line_up_in_display() {
    for n in 2..=6 {
        expect_line(
            n,
            "In Display: the name 22 wide on the left, the price 10 wide on the right, 2 decimals.",
        );
    }
    assert!(
        code().contains("implfmt::DisplayforItem"),
        "\nKeep the row layout in Display for Item, like the receipt on day 8.\n"
    );
}

#[test]
fn dashes_and_subtotal() {
    expect_line(7, "32 dashes: an empty value with - as the fill.");
    expect_line(8, "Add up the five prices: design.price + logo.price + ...");
    assert!(
        !code().contains("1909.87"),
        "\nLet Rust add up the prices. Don't type the subtotal.\n"
    );
}

#[test]
fn tax_and_total() {
    expect_line(9, "The tax is 8% of the subtotal:  subtotal * 0.08");
    expect_line(10, "The total is the subtotal plus the tax.");
    let code = code();
    assert!(
        code.contains("0.08") && !code.contains("152.79") && !code.contains("2062.66"),
        "\nWork out the tax with 0.08, and the total from it. Don't type the answers.\n"
    );
}

#[test]
fn debug_dump_on_standard_error() {
    let (_, stderr) = run();
    assert_eq!(
        stderr, DUMP,
        "\nPrint each item with eprintln! and {{:#?}}, in the same order as the invoice.\n"
    );
}

#[test]
fn invoice_is_eleven_clean_lines() {
    let (stdout, _) = run();
    assert!(
        !stdout.contains("Item {"),
        "\nThe debug dump goes to standard error (eprintln!), so the invoice stays clean.\n"
    );
    assert_eq!(
        stdout.lines().count(),
        INVOICE.len(),
        "\nThe invoice should be exactly {} lines.\n",
        INVOICE.len()
    );
}
