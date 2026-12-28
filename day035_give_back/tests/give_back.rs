//! Checks for the Day 35 exercise. Run them from the repo folder:
//!
//!     cargo test -p day035_give_back
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 10] = [
    "hello, Ada",
    "bye, Ada",
    "shout: hey!!",
    "measure: strawberry 10",
    "longer: banana",
    "longer: apple",
    "longer: plum",
    "unpack: that was for Ada",
    "unpack: a red scarf",
    "card: Get well soon! A B C D",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day035_give_back"))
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
        &["hello,", "bye,"],
        "greet has to give the name back: with an arrow, and with name in the last line. And warm_up has to catch it.",
    );
}

#[test]
fn shouts() {
    expect_lines(
        &["shout"],
        "Push '!' two times, and give the text back. The parameter needs a mut, because the text changes.",
    );
}

#[test]
fn measures() {
    expect_lines(
        &["measure"],
        "Ask for the length first, and then give back both, in a tuple: (text, n).",
    );
}

#[test]
fn finds_the_longer_one() {
    expect_lines(
        &["longer"],
        "Compare a.len() and b.len(). With the same length, the first text comes back.",
    );
}

#[test]
fn unpacks_a_parcel() {
    expect_lines(
        &["unpack"],
        "Take out parcel.inside with let. After that, you can still print parcel.to.",
    );
    assert!(
        !body("unpack").contains(".clone()"),
        "\nYou don't need a clone here: take parcel.inside out, and it's yours.\n"
    );
}

#[test]
fn challenge_card() {
    expect_lines(
        &["card"],
        "In every round, catch the card again: card = sign(card, letter);",
    );
    assert!(
        body("pass_around").contains("for")
            || body("pass_around").contains("while")
            || body("pass_around").contains("loop"),
        "\nUse a loop, so it works for everybody on the list.\n"
    );
}
