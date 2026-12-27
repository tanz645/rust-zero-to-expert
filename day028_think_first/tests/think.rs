//! Checks for the Day 28 exercise. Run them from the repo folder:
//!
//!     cargo test -p day028_think_first
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 15] = [
    "digit sum of 472: 13",
    "digit sum of 90210: 12",
    "7 has 1 digits",
    "472 has 3 digits",
    "90210 has 5 digits",
    "biggest digit of 472: 7",
    "biggest digit of 90210: 9",
    "biggest digit of 118: 8",
    "price 60: 3 weeks",
    "price 100: 4 weeks",
    "price 101: 5 weeks",
    "from 1 to 1: 0 steps",
    "from 6 to 1: 8 steps",
    "from 7 to 1: 16 steps",
    "from 27 to 1: 111 steps",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day028_think_first"))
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

/// Checks the lines with one of `marks` in them, in order.
/// Other tasks can be unfinished: each test looks only at its own lines.
fn expect_lines(marks: &[&str], hint: &str) {
    let ours = |line: &&str| marks.iter().any(|mark| line.contains(mark));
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

/// The body of one function, without comments, spaces or line breaks: from its line `fn name(`
/// to the next line that starts with `fn`, or nothing if it isn't there.
fn body(name: &str) -> String {
    let start = format!("fn {name}(");
    let mut lines = SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or("").trim())
        .skip_while(|line| !line.starts_with(&start));
    let first = lines.next().unwrap_or("");
    let rest: String = lines.take_while(|line| !line.starts_with("fn ")).collect();
    let body = format!("{first}{rest}")
        .split_whitespace()
        .collect::<String>();
    body.split_once('(')
        .map_or(String::new(), |(_, body)| body.to_string())
}

#[test]
fn warm_up() {
    expect_lines(&["digit sum"], "Only one word is missing in digit_sum.");
}

#[test]
fn counts_digits() {
    expect_lines(
        &[" has "],
        "Turn the five lines above count_digits into Rust, one at a time.",
    );
    uses_a_loop("count_digits");
}

#[test]
fn finds_the_biggest_digit() {
    expect_lines(
        &["biggest digit"],
        "Look at every digit, and keep the biggest one so far.",
    );
    uses_a_loop("biggest_digit");
}

#[test]
fn weeks_until_you_have_enough() {
    expect_lines(
        &["price "],
        "By hand, for 60: 10, then 10 + 20 = 30, then 30 + 30 = 60. That's 3 weeks.",
    );
    uses_a_loop("weeks_to_save");
}

#[test]
fn challenge_short_way_to_one() {
    expect_lines(
        &["from 1 ", "from 6 ", "from 7 "],
        "Print the number in every round, and compare it with your work by hand.",
    );
    uses_a_loop("steps_to_one");
}

#[test]
fn challenge_long_way_to_one() {
    expect_lines(
        &["from 27 "],
        "It's a long way: from 27, the number goes up to 9232 first.",
    );
    uses_a_loop("steps_to_one");
}

/// Checks that the answer comes from a loop, not from a number typed in by hand.
fn uses_a_loop(name: &str) {
    let body = body(name);
    assert!(
        ["while", "loop", "for"]
            .iter()
            .any(|word| body.contains(word)),
        "\nLet the program find the answer: {name} needs a loop.\n"
    );
}
