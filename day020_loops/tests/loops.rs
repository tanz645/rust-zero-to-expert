//! Checks for the Day 20 exercise. Run them from the repo folder:
//!
//!     cargo test -p day020_loops
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 4] = [
    "key: floor 3, room 2",
    "sum without threes: 37",
    "7 and 13 divide 91",
    "24 and 10: 4 and 6",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day020_loops"))
        .stdout(Stdio::piped())
        .spawn()
        .expect("could not run the program");
    let start = Instant::now();
    while child.try_wait().expect("could not check").is_none() {
        if start.elapsed() > Duration::from_secs(5) {
            child.kill().expect("could not stop the program");
            child.wait().expect("could not stop the program");
            panic!("\nThe program never stopped: one of your loops has no way out.\n");
        }
        sleep(Duration::from_millis(10));
    }
    let out = child.wait_with_output().expect("could not read the output");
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
    expect_line(1, "Spell the label the same way in both places: 'hotel");
}

#[test]
fn skip_the_threes() {
    expect_line(
        2,
        "When n % 3 == 0, continue. Put it before  sum += n  and after  n += 1.",
    );
    assert!(
        code().contains("continue;"),
        "\nSkip the multiples of 3 with  continue\n"
    );
}

#[test]
fn first_number() {
    expect_line(
        3,
        "Each round: n += 1. Then, if n % 7 == 0 && n % 13 == 0, break n.",
    );
    assert!(
        code().contains("letfirst=loop{") || code().contains("letfirst:i32=loop{"),
        "\nLet the loop hand back the number:  let first = loop {{ ... }};\n"
    );
}

#[test]
fn challenge_pair() {
    expect_line(
        4,
        "a goes from 1 up. For each a, b goes from 1 to 9. Check a * b and a + b.",
    );
}

#[test]
fn challenge_label() {
    let code = code();
    let search = code.split("letpair").nth(1).unwrap_or("");
    assert!(
        search.starts_with("='") && search.contains(":loop{") && search.contains("break'"),
        "\nName the outer loop, and leave both with a value:  let pair = 'search: loop {{ ... break 'search (a, b); ... }};\n"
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
