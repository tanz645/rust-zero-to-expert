//! Checks for the Day 29 exercise. Run them from the repo folder:
//!
//!     cargo test -p day029_math_toolkit
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 15] = [
    "is 1 prime? false",
    "is 91 prime? false",
    "is 97 prime? true",
    "2 to the power of 10: 1024",
    "5 to the power of 3: 125",
    "7 to the power of 0: 1",
    "12 has 6 divisors",
    "13 has 2 divisors",
    "1 has 1 divisors",
    "the next prime after 13: 17",
    "the next prime after 20: 23",
    "the next prime after 89: 97",
    "gcd of 48 and 18: 6",
    "gcd of 5 and 7: 1",
    "gcd, huge numbers: 500000000",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day029_math_toolkit"))
        .stdout(Stdio::piped())
        .spawn()
        .expect("could not run the program");
    let start = Instant::now();
    while child.try_wait().expect("could not check").is_none() {
        if start.elapsed() > Duration::from_secs(5) {
            child.kill().expect("could not stop the program");
            child.wait().expect("could not stop the program");
            panic!(
                "\nThe program didn't finish in 5 seconds. Does a loop have no way out? Or does gcd still try every number?\n"
            );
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
    expect_lines(
        &["prime? "],
        "After the loop, nobody divided n. So is it prime?",
    );
}

#[test]
fn finds_powers() {
    expect_lines(
        &["to the power of"],
        "Start with 1, and multiply by base, once for every round.",
    );
    uses_a_loop("power");
}

#[test]
fn counts_the_divisors() {
    expect_lines(
        &["divisors"],
        "Try every number from 1 to n, and count the ones that divide n.",
    );
    uses_a_loop("count_divisors");
}

#[test]
fn finds_the_next_prime() {
    expect_lines(
        &["the next prime"],
        "Start with n + 1. As long as it isn't prime, add 1.",
    );
    assert!(
        body("next_prime").contains("is_prime("),
        "\nLet is_prime do the hard part: call it inside next_prime.\n"
    );
}

#[test]
fn challenge_gcd() {
    expect_lines(
        &["gcd of 48", "gcd of 5 "],
        "Follow the four lines above gcd, one round at a time.",
    );
    uses_a_loop("gcd");
}

#[test]
fn challenge_fast_gcd() {
    expect_lines(
        &["huge numbers"],
        "Follow the four lines above gcd, one round at a time.",
    );
    uses_a_loop("gcd");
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
