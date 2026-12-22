//! Checks for the Day 19 exercise. Run them from the repo folder:
//!
//!     cargo test -p day019_if_else
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 5] = [
    "rain: true, take an umbrella",
    "95: A, 85: B, 74: C, 40: F",
    "age 10: ticket 5",
    "7 is odd",
    "1900: 365, 2000: 366, 2023: 365, 2024: 366",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day019_if_else"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks that line `n` (counting from 1) is exactly what it should be.
fn expect_line(n: usize, hint: &str) {
    let want = EXPECTED[n - 1];
    let stdout = run();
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
fn warm_up() {
    expect_line(
        1,
        "If it doesn't compile: both roads need the same type. Make the second one text too.",
    );
    assert!(
        code().contains("}else{\"leavetheumbrella\"}"),
        "\nThe second road should hand back  \"leave the umbrella\"\n"
    );
}

#[test]
fn grade_calculator() {
    expect_line(
        2,
        "In grade: else if score >= 80 gives 'B', then else if score >= 70 gives 'C'.",
    );
}

#[test]
fn ticket_price() {
    expect_line(
        3,
        "Under 12 pays 5, 65 or older pays 7, everyone else pays 12.",
    );
    let code = code();
    assert!(
        code.contains("letprice=if"),
        "\nLet the if hand back the price:  let price = if age < 12 {{ ... }} else ... ;\n"
    );
    let price = code.split("letprice=if").nth(1).unwrap_or("");
    let price = price.split("};").next().unwrap_or("");
    assert!(
        price.contains("elseif")
            && price.contains("65")
            && price.contains("12")
            && price.contains("7"),
        "\nThere are three prices, so you need an else if for 65 or older.\n"
    );
}

#[test]
fn even_or_odd() {
    expect_line(4, "7 % 2 is 1, so 7 is odd.");
    assert!(
        code().contains(",ifnumber%2"),
        "\nPut the if inside println!, after the text and a comma:  if number % 2 == 0 {{ ... }}\n"
    );
}

#[test]
fn challenge_leap_years() {
    expect_line(
        5,
        "Check 400 first, then 100, then 4. The first true road wins.",
    );
}

#[test]
fn prints_five_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
