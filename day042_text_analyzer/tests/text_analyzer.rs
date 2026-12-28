//! Checks for the Day 42 exercise. Run them from the repo folder:
//!
//!     cargo test -p day042_text_analyzer
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 10] = [
    "shout: HELLO",
    "shortest: big",
    "shortest: Go",
    "longer than 3: 1",
    "longer than 4: 2",
    "backwards: barc",
    "backwards: desserts",
    "sentence 1: true",
    "sentence 2: false",
    "sentence 3: true",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day042_text_analyzer"))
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
        &["shout"],
        "to_uppercase makes a new text. So the arrow of shout should say String, not &str.",
    );
}

#[test]
fn finds_the_shortest() {
    expect_lines(
        &["shortest"],
        "It's longest_word, the other way round: start with the whole text, clean every word, and look for a smaller len().",
    );
}

#[test]
fn counts_the_long_words() {
    expect_lines(
        &["longer than"],
        "Clean the word first, then compare its len() with letters. red has 3 letters, and 3 isn't more than 3.",
    );
}

#[test]
fn turns_a_word_around() {
    expect_lines(
        &["backwards"],
        "A new String, and then every letter from word.chars().rev() goes in with push.",
    );
}

#[test]
fn challenge_sentence() {
    expect_lines(
        &["sentence"],
        "First collect only the letters, all of them small. Then turn that text around, and compare the two.",
    );
}

#[test]
fn gives_back_a_window() {
    let code = body("shortest_word");
    assert!(
        code.contains("->&str")
            && !code.contains("clone")
            && !code.contains("to_string")
            && !code.contains("to_owned")
            && !code.contains("String"),
        "\nshortest_word should give back a window (&str), without a copy.\n"
    );
}
