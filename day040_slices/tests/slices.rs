//! Checks for the Day 40 exercise. Run them from the repo folder:
//!
//!     cargo test -p day040_slices
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 13] = [
    "hi, Ada Lovelace!",
    "hi, Ada!",
    "hi, Bob!",
    "file: photo",
    "file: cat",
    "file: notes",
    "first half: [12, 45, 7]",
    "first half: [1, 2]",
    "best of all: 88",
    "best of the first half: 45",
    "warmest day: -3",
    "last word: Rust",
    "last word: crab",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day040_slices"))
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
        &["hi"],
        "Change one type in the first line of greet: &str takes a whole text, a part of it, and a text in quotes.",
    );
}

#[test]
fn cuts_the_ending() {
    expect_lines(
        &["file"],
        "file.find('.') gives you Some(dot) or None. Up to the dot, that's &file[..dot].",
    );
}

#[test]
fn takes_the_first_half() {
    expect_lines(
        &["first half"],
        "Half of the list is numbers.len() / 2. The slice ends there.",
    );
}

#[test]
fn finds_the_biggest() {
    expect_lines(
        &["best", "warmest"],
        "Start with numbers[0], not with 0. In the loop, n is a reference, so write *n to get the number.",
    );
}

#[test]
fn challenge_last_word() {
    expect_lines(
        &["last word"],
        "rfind gives you the place of the last space. The word starts one place after it.",
    );
}

#[test]
fn borrows_only() {
    for name in ["without_ending", "first_half", "biggest", "last_word"] {
        let code = body(name);
        assert!(
            !code.contains("String")
                && !code.contains("clone")
                && !code.contains("to_owned")
                && !code.contains("format!"),
            "\n{name} should only borrow. A slice is enough: you don't have to copy anything.\n"
        );
    }
}
