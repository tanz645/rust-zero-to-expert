//! Checks for the Day 33 exercise. Run them from the repo folder:
//!
//!     cargo test -p day033_copy_clone
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 7] = [
    "badge: Ferris | Ferris",
    "simple types: [true, false, true, true]",
    "group types: [true, false, true, false]",
    "order: me: tea for 3, you: tea for 3",
    "typed: help",
    "typed: cat!",
    "two undos: abd",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day033_copy_clone"))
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
        &["badge"],
        "The name is needed twice, so one of them has to be a clone.",
    );
}

#[test]
fn sorts_simple_types() {
    expect_lines(
        &["simple types"],
        "At least one answer isn't right. Ask: is there a shelf in the warehouse? If yes, it moves.",
    );
}

#[test]
fn sorts_group_types() {
    expect_lines(
        &["group types"],
        "At least one answer isn't right. A tuple or an array is only copied when everything in it is copied.",
    );
}

#[test]
fn removes_two_clones() {
    expect_lines(
        &["order"],
        "The text should still be the same, just with fewer clones.",
    );
    assert!(
        body("order").matches("String::from").count() == 1,
        "\nMake only one tea with String::from, and get the second one with a clone.\n"
    );
    assert!(
        body("order").matches(".clone()").count() == 1,
        "\nOnly one clone is needed. A number is copied anyway, and the last one who needs the drink can simply take it.\n"
    );
}

#[test]
fn challenge_undo_key() {
    expect_lines(
        &["typed:"],
        "Before every normal key: saved = text.clone(). For '<': text gets the saved text, and nothing is pushed.",
    );
}

#[test]
fn challenge_two_undos() {
    expect_lines(
        &["two undos"],
        "The second '<' goes back to the same saved text. So saved must still have it after the first one: clone it.",
    );
}
