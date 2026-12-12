//! Checks for the Day 13 exercise. Run them from the repo folder:
//!
//!     cargo test -p day013_tuples
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 6] = [
    "humidity: 61 %",
    "23.5 °C, 61 %, raining: true",
    "home 2 : away 1",
    "min 2, max 9, average 5",
    "((1, 2), (3, 4))",
    "((1, 3), (2, 4))",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day013_tuples"))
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
        "If it doesn't compile: the reading has three values, numbered 0, 1 and 2. The humidity is the second one.",
    );
    assert!(
        code().contains("reading.1"),
        "\nRead the humidity with  reading.1\n"
    );
}

#[test]
fn take_apart() {
    expect_line(
        2,
        "Take the reading apart with  let (temp, humidity, raining) = reading;  then put the names in the slots.",
    );
    let code = code();
    assert!(
        code.contains("let(") && code.contains(")=reading;"),
        "\nTake the reading apart with let:  let (temp, humidity, raining) = reading;\n"
    );
}

#[test]
fn keep_score() {
    expect_line(
        3,
        "Make the score mut, then add 2 to score.0 and 1 to score.1",
    );
    let code = code();
    assert!(
        code.contains("letmutscore"),
        "\nTo change a part, the whole tuple has to be mut:  let mut score = (0, 0);\n"
    );
    assert!(
        (code.contains("score.0+=") || code.contains("score.0="))
            && (code.contains("score.1+=") || code.contains("score.1=")),
        "\nChange the parts one by one:  score.0 += 2;  and  score.1 += 1;\n"
    );
}

#[test]
fn stats_returns_three() {
    expect_line(
        4,
        "stats should hand back (smallest, biggest, average). The average of 4, 9 and 2 is 5.",
    );
    let code = code();
    assert!(
        code.contains(".min(") && code.contains(".max("),
        "\nWork the answers out from a, b and c, with .min( and .max(  Don't type 2.0 and 9.0.\n"
    );
    assert!(
        code.contains("/3.0"),
        "\nThe average is the sum divided by 3.0:  (a + b + c) / 3.0\n"
    );
}

#[test]
fn challenge_flip_grid() {
    expect_line(5, "Keep the grid as it is: ((1, 2), (3, 4))");
    expect_line(
        6,
        "The first row of flipped is the first column of grid: grid.0.0 and grid.1.0",
    );
    let code = code();
    assert!(
        !code.contains("((1,3),(2,4))"),
        "\nBuild flipped from grid's values, like grid.1.0. Don't type the answer.\n"
    );
    assert!(
        code.contains("grid.1.0") || code.contains(")=grid;"),
        "\nReach into the grid with two dots, like  grid.1.0  (or take it apart with let).\n"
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
