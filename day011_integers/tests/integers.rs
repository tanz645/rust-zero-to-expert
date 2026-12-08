//! Checks for the Day 11 exercise. Run them from the repo folder:
//!
//!     cargo test -p day011_integers
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see which methods you used.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 9] = [
    "volume: 260",
    "i8: -128 to 127",
    "u16: 0 to 65535",
    "i64: -9223372036854775808 to 9223372036854775807",
    "health: 10, then 0",
    "odometer: 65530, then 4",
    "balance: 100",
    "withdraw 30: Some(70)",
    "withdraw 150: None",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day011_integers"))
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
fn warm_up_volume() {
    expect_line(
        1,
        "If it doesn't compile: 250 + 10 doesn't fit in a u8 (0 to 255). Give volume a bigger type, like u16.",
    );
    assert!(
        code().contains("volume+10"),
        "\nKeep  volume + 10:  change the type, not the sum.\n"
    );
}

#[test]
fn min_and_max() {
    expect_line(
        2,
        "Print the limits with i8::MIN and i8::MAX, like:  println!(\"i8: {} to {}\", i8::MIN, i8::MAX);",
    );
    expect_line(3, "The same for u16: u16::MIN and u16::MAX.");
    expect_line(4, "The same for i64: i64::MIN and i64::MAX.");
    let code = code();
    for name in ["i8", "u16", "i64"] {
        assert!(
            code.contains(&format!("{name}::MIN")) && code.contains(&format!("{name}::MAX")),
            "\nUse {name}::MIN and {name}::MAX: let Rust tell you the limits, don't type them.\n"
        );
    }
}

#[test]
fn health_bar_saturates() {
    expect_line(
        5,
        "10 - 30 doesn't fit in a u8. saturating_sub stops at the edge: 0.",
    );
    assert!(
        code().contains("health.saturating_sub(30)"),
        "\nTake the damage with  health.saturating_sub(30)\n"
    );
}

#[test]
fn odometer_wraps() {
    expect_line(
        6,
        "A u16 tops out at 65535. 65530 + 10 rolls over, like an odometer: use wrapping_add.",
    );
    assert!(
        code().contains("odometer.wrapping_add(10)"),
        "\nDrive with  odometer.wrapping_add(10)\n"
    );
}

#[test]
fn challenge_bank_checked() {
    expect_line(7, "Keep the balance line as it is.");
    expect_line(
        8,
        "Withdraw with balance.checked_sub(30), and print it with {:?}: it fits, so it's Some(70).",
    );
    expect_line(
        9,
        "150 is more than the balance: checked_sub(150) gives back None.",
    );
    let code = code();
    assert!(
        code.contains("balance.checked_sub(30)") && code.contains("balance.checked_sub(150)"),
        "\nUse  balance.checked_sub(30)  and  balance.checked_sub(150),  printed with {{:?}}\n"
    );
}

#[test]
fn prints_nine_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
