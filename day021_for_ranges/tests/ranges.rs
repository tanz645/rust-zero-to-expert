//! Checks for the Day 21 exercise. Run them from the repo folder:
//!
//!     cargo test -p day021_for_ranges
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 14] = [
    "3...",
    "2...",
    "1...",
    "Liftoff!",
    "sum of 1 to 100: 5050",
    "lap 3",
    "lap 2",
    "lap 1",
    "loading: 0%",
    "loading: 25%",
    "loading: 50%",
    "loading: 75%",
    "loading: 100%",
    "day 11: 1024 coins",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop that never ends can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day021_for_ranges"))
        .stdout(Stdio::piped())
        .spawn()
        .expect("could not run the program");
    let start = Instant::now();
    while child.try_wait().expect("could not check").is_none() {
        if start.elapsed() > Duration::from_secs(5) {
            child.kill().expect("could not stop the program");
            child.wait().expect("could not stop the program");
            panic!(
                "\nThe program never stopped: one of your while loops never changes what it checks.\n"
            );
        }
        sleep(Duration::from_millis(10));
    }
    let out = child.wait_with_output().expect("could not read the output");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks the lines that start with one of `starts`, in order.
/// Other tasks can be unfinished: each test looks only at its own lines.
fn expect_lines(starts: &[&str], hint: &str) {
    let ours = |line: &&str| starts.iter().any(|start| line.starts_with(start));
    let stdout = run();
    let got: Vec<&str> = stdout.lines().filter(ours).collect();
    let want: Vec<&str> = EXPECTED.into_iter().filter(ours).collect();
    assert_eq!(
        got,
        want,
        "\nIt should print:\n{}\n\nbut it printed:\n{}\n\n{hint}\n",
        want.join("\n"),
        got.join("\n")
    );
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
    expect_lines(
        &["3...", "2...", "1...", "0...", "Liftoff!"],
        "Make fuel changeable:  let mut fuel = 3;",
    );
    assert!(
        code().contains("whilefuel>0{"),
        "\nKeep the while loop:  while fuel > 0\n"
    );
}

#[test]
fn sum_with_for() {
    expect_lines(
        &["sum"],
        "Make total mut. Then, for every n in 1..=100, add n to total. Print it after the loop.",
    );
    assert!(
        code().contains("in1..=100{") || code().contains("in1..101{"),
        "\nAdd them up with a for loop:  for n in 1..=100\n"
    );
}

#[test]
fn laps_with_rev() {
    expect_lines(
        &["lap"],
        "Put the range in brackets first, then turn it around:  (1..=3).rev()",
    );
}

#[test]
fn loading_with_step_by() {
    expect_lines(
        &["loading"],
        "Start at 0, include 100, and jump 25 at a time:  (0..=100).step_by(25)",
    );
    assert!(
        code().contains(".step_by(25)"),
        "\nJump with  .step_by(25)  instead of writing every line\n"
    );
}

#[test]
fn challenge_coins() {
    expect_lines(
        &["day"],
        "While coins is less than 1000: add 1 to day, and double coins. Print once, after the loop.",
    );
    assert!(
        code().contains("whilecoins"),
        "\nLet a while loop find the day:  while coins < 1000\n"
    );
}

#[test]
fn prints_every_line_in_order() {
    let stdout = run();
    let got: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        got,
        EXPECTED,
        "\nThe finished program prints exactly {} lines, in the order of the tasks.\n",
        EXPECTED.len()
    );
}
