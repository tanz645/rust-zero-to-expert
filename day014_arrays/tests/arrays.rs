//! Checks for the Day 14 exercise. Run them from the repo folder:
//!
//!     cargo test -p day014_arrays
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 6] = [
    "sunday: 5600",
    "total: 53600, best: Some(12000)",
    "weekdays: [4200, 8100, 6500, 9900, 7300]",
    "weekend: [12000, 5600]",
    "latest first: [5600, 12000, 7300, 9900, 6500, 8100, 4200]",
    "week: 53600, weekdays: 36000, weekend: 17600",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day014_arrays"))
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
        "If it doesn't compile: seven days have the indexes 0 to 6, so index 7 is out of bounds.",
    );
    let code = code();
    assert!(
        code.contains("steps[6]") || code.contains("steps[steps.len()-1]"),
        "\nSunday is the last of seven days: steps[6]\n"
    );
}

#[test]
fn sum_and_max() {
    expect_line(
        2,
        "Add up with steps.iter().sum(), and find the best day with steps.iter().max(), printed with {:?}",
    );
    let code = code();
    assert!(
        code.contains("steps.iter().sum()"),
        "\nWork out the total with  steps.iter().sum().  Don't type the answer.\n"
    );
    assert!(
        code.contains("steps.iter().max()"),
        "\nFind the best day with  steps.iter().max()\n"
    );
}

#[test]
fn weekdays_and_weekend() {
    expect_line(
        3,
        "The weekdays are the first five days: indexes 0 up to 5, so &steps[..5]",
    );
    expect_line(4, "The weekend is from index 5 to the end: &steps[5..]");
    let code = code();
    assert!(
        code.contains("&steps[..5]") || code.contains("&steps[0..5]"),
        "\nTake the weekdays as a slice of steps:  &steps[..5]\n"
    );
    assert!(
        code.contains("&steps[5..]") || code.contains("&steps[5..7]"),
        "\nTake the weekend as a slice of steps:  &steps[5..]\n"
    );
}

#[test]
fn latest_first() {
    expect_line(
        5,
        "Copy the week with  let mut latest_first = steps;  then call  latest_first.reverse();",
    );
    assert!(
        code().contains("latest_first.reverse()"),
        "\nFlip the copy with  latest_first.reverse().  Don't type the numbers backwards.\n"
    );
}

#[test]
fn challenge_slice_totals() {
    expect_line(
        6,
        "Add up each slice the way you added up the week: weekdays.iter().sum() and weekend.iter().sum()",
    );
    let code = code();
    assert!(
        code.contains("weekdays.iter().sum()") && code.contains("weekend.iter().sum()"),
        "\nAdd up each slice:  weekdays.iter().sum()  and  weekend.iter().sum().  Don't type the answer.\n"
    );
}

#[test]
fn prints_six_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
