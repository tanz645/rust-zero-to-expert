//! Checks for the Day 9 exercise. Run them from the repo folder:
//!
//!     cargo test -p day009_variables
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::path::Path;
use std::process::Command;

/// The exercise file, read as text so the tests can see how you changed the variables.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 4] = [
    "Ferris scored 250.",
    "Coins left: 4, tickets: 30",
    "Ferris trades 30 tickets for a sticker.",
    "queue: Ferris, Cargo, Rust",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day009_variables"))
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

/// The source code with every comment taken out.
fn code() -> String {
    SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// True if the code (comments left out) has `name`, then spaces, then `rest`, like "coins -=".
fn has(name: &str, rest: &str) -> bool {
    code()
        .split(name)
        .skip(1)
        .any(|after| after.trim_start().starts_with(rest))
}

#[test]
fn warm_up_score() {
    expect_line(
        1,
        "If it doesn't compile: read the help line. A variable that changes needs mut.",
    );
}

#[test]
fn two_games_change_coins_and_tickets() {
    expect_line(
        2,
        "Two games: each costs 3 coins and wins 15 tickets. That's 10 - 3 - 3 = 4 coins and 15 + 15 = 30 tickets.",
    );
    assert!(
        has("coins", "-=") && has("tickets", "+="),
        "\nChange the values with -= and +=, like  coins -= 3;  and  tickets += 15;\n"
    );
}

#[test]
fn trade_line() {
    expect_line(
        3,
        "The trade line uses tickets, so it shows 30 once the games are played.",
    );
}

#[test]
fn no_warnings() {
    // Compile src/main.rs the way cargo does, and read what the compiler says.
    let dir = std::env::temp_dir().join("day009_variables_check");
    std::fs::create_dir_all(&dir).expect("could not make a temporary folder");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let out = Command::new(std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into()))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "--edition",
            "2024",
            "--emit=metadata",
            "--crate-name",
            "day009_check",
            "--out-dir",
        ])
        .arg(&dir)
        .arg(&src)
        .output()
        .expect("could not run rustc");
    let said = String::from_utf8_lossy(&out.stderr);
    let warnings: Vec<&str> = said.lines().filter(|l| l.starts_with("warning")).collect();
    assert!(
        warnings.is_empty(),
        "\ncargo run should show no warnings, but the compiler says:\n{}\n\
         A variable that never changes doesn't need mut. Remove the mut the help line points at.\n",
        warnings.join("\n")
    );
}

#[test]
fn challenge_queue_moves() {
    expect_line(
        4,
        "The queue moves: first goes into temp, second moves to first, third to second, temp to third.",
    );
    let code = code();
    assert!(
        code.contains(r#"first = "Rust""#)
            && code.contains(r#"second = "Ferris""#)
            && code.contains(r#"third = "Cargo""#),
        "\nKeep  first = \"Rust\",  second = \"Ferris\"  and  third = \"Cargo\"  where they start: move them with code, not by retyping.\n"
    );
    assert!(
        has("let temp", "= first")
            && has("first", "= second")
            && has("second", "= third")
            && has("third", "= temp"),
        "\nUse a fourth variable:  let temp = first;  first = second;  second = third;  third = temp;\n"
    );
}

#[test]
fn prints_four_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
