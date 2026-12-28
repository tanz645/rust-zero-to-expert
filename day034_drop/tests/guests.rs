//! Checks for the Day 34 exercise. Run them from the repo folder:
//!
//!     cargo test -p day034_drop
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 16] = [
    "hello, Ada",
    "bye, Ada",
    "order: ['C', 'B', 'A', 'D']",
    "lunch: Bob eats soup",
    "bye, Bob",
    "lunch: the table is free",
    "party: Eva, Finn and Gina",
    "bye, Eva",
    "bye, Finn",
    "bye, Gina",
    "light on: kitchen",
    "light on: bath",
    "light off: bath",
    "light on: bedroom",
    "light off: bedroom",
    "light off: kitchen",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day034_drop"))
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
        &["Ada"],
        "Say hello first. After drop(ada), nobody can talk to Ada any more.",
    );
}

#[test]
fn predicts_the_order() {
    expect_lines(
        &["order:"],
        "Go down line by line. At a closing brace, the newest guest in this block goes first.",
    );
}

#[test]
fn lunch_with_a_block() {
    expect_lines(
        &["lunch", "bye, Bob"],
        "Put Bob and his soup into a block of their own. He leaves at its closing brace.",
    );
    assert!(
        !body("lunch").contains("drop("),
        "\nThis time without drop(): let the closing brace of a block do it.\n"
    );
}

#[test]
fn party_in_order() {
    expect_lines(
        &["party", "Eva", "Finn", "Gina"],
        "Don't wait for the closing brace: use drop() three times, in the right order.",
    );
}

#[test]
fn challenge_lights_go_off() {
    let stdout = run();
    for room in ["kitchen", "bath", "bedroom"] {
        let off = format!("light off: {room}");
        let count = stdout.lines().filter(|line| *line == off).count();
        assert!(
            count == 1,
            "\n\"{off}\" should be there once, but it was there {count} times. Write impl Drop for Light, just like the one for Guest.\n"
        );
    }
}

#[test]
fn challenge_evening() {
    expect_lines(
        &["light"],
        "The bath light has to go off before the bedroom light goes on. A block or drop() can do that.",
    );
}
