//! Checks for the Day 15 exercise. Run them from the repo folder:
//!
//!     cargo test -p day015_casting
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 5] = [
    "cost: 37.5",
    "guesses: (9, 4, 254)",
    "average: 7.5",
    "today: 21.5 degrees, seat: (2, 3)",
    "secret: R becomes U",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day015_casting"))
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
        "If it doesn't compile: Rust won't multiply an integer by a float. Cast first: tickets as f64 * price",
    );
    assert!(
        code().contains("ticketsasf64"),
        "\nFix it with as:  tickets as f64 * price\n"
    );
}

#[test]
fn predict_three_casts() {
    expect_line(
        2,
        "Check each guess: as cuts the part after the point off a float, and an integer that doesn't fit in a u8 keeps only its last 8 bits (-1i32 as u8 is 255).",
    );
    let code = code();
    let guesses = code
        .split(';')
        .find(|statement| statement.contains("letguesses"))
        .expect("\nKeep the line  let guesses: (i32, u8, u8) = ...\n");
    assert!(
        !guesses.contains("as"),
        "\nWrite your guesses as plain numbers, like (1, 2, 3). Don't let the computer do the casts.\n"
    );
}

#[test]
fn exact_average() {
    expect_line(
        3,
        "Cast both numbers to f64 before dividing:  points as f64 / games as f64",
    );
    let code = code();
    assert!(
        code.contains("pointsasf64") && code.contains("gamesasf64"),
        "\nCast both numbers with as:  points as f64 / games as f64\n"
    );
}

#[test]
fn type_aliases() {
    expect_line(
        4,
        "Keep the values 21.5 and (2, 3), and the println! as it is.",
    );
    let code = code();
    assert!(
        code.contains("typeCelsius=f64;"),
        "\nAbove fn main, give f64 a second name:  type Celsius = f64;\n"
    );
    assert!(
        code.contains("typeSeat=(u8,u8);"),
        "\nAbove fn main, give the tuple a name:  type Seat = (u8, u8);\n"
    );
    assert!(
        code.contains("lettoday:Celsius=") && code.contains("letseat:Seat="),
        "\nUse the new names:  let today: Celsius = 21.5;  and  let seat: Seat = (2, 3);\n"
    );
}

#[test]
fn challenge_secret_code() {
    expect_line(
        5,
        "R is 82. Add 3 and you get 85, which is U.  (letter as u8 + 3) as char",
    );
    let code = code();
    assert!(
        code.contains("letterasu8") && code.contains("aschar"),
        "\nUse as both ways: letter as u8, then add 3, then as char. Don't type the letter U.\n"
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
