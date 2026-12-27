//! Checks for the Day 31 exercise. Run them from the repo folder:
//!
//!     cargo test -p day031_stack_heap
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 11] = [
    "excited: Hi!",
    "snippet A: (13, 0)",
    "snippet B: (24, 6)",
    "snippet C: (60, 7)",
    "snippet D: (32, 3)",
    "1 star: *",
    "5 stars: *****",
    "shelves for 8 letters: 1",
    "shelves for 9 letters: 2",
    "shelves for 100 letters: 5",
    "shelves for 1000 letters: 8",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day031_stack_heap"))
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
    expect_lines(
        &["excited"],
        "The text changes, so the variable needs one more word.",
    );
}

#[test]
fn worksheet_a_and_b() {
    expect_lines(
        &["snippet A", "snippet B"],
        "A String is 24 bytes on the stack, and its letters are on the heap. Numbers and chars are only on the stack. A char is 4 bytes.",
    );
}

#[test]
fn worksheet_c_and_d() {
    expect_lines(
        &["snippet C", "snippet D"],
        "C: an array with numbers is on the stack. D: there are two plates at that moment, one for main and one for show.",
    );
}

#[test]
fn builds_stars() {
    expect_lines(
        &["star:", "stars:"],
        "Start with String::new(), and push a star n times.",
    );
}

#[test]
fn challenge_counts_new_shelves() {
    expect_lines(
        &["shelves for 8 ", "shelves for 9 "],
        "Keep the old capacity in a variable. After every push, compare: is it a new number? Then count it.",
    );
}

#[test]
fn challenge_1000_letters() {
    expect_lines(
        &["shelves for 100"],
        "The shelves have 8, 16, 32, 64 places, and so on. Let the program count them with capacity().",
    );
    assert!(
        body("new_shelves").contains("capacity()"),
        "\nLet the program find the answer: new_shelves should use capacity().\n"
    );
}
