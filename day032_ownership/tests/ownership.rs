//! Checks for the Day 32 exercise. Run them from the repo folder:
//!
//!     cargo test -p day032_ownership
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 9] = [
    "greeting: Hello, Ferris!",
    "puzzles A to C: [true, false, true]",
    "puzzles D to F: [false, true, true]",
    "swapped: coffee | tea",
    "longest: teapot",
    "game, 0 rounds: pearl | stone | shell",
    "game, 1 round: shell | pearl | stone",
    "game, 2 rounds: stone | shell | pearl",
    "game, 100 rounds: shell | pearl | stone",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day032_ownership"))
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
        &["greeting"],
        "After let guest = name, the new owner is guest.",
    );
}

#[test]
fn puzzles_a_b_c() {
    expect_lines(
        &["puzzles A"],
        "At least one answer isn't right. Go down line by line: who has the key? A number is copied, a String moves. In B, look at the if: the compiler doesn't know the number either way.",
    );
}

#[test]
fn puzzles_d_e_f() {
    expect_lines(
        &["puzzles D"],
        "At least one answer isn't right. D: what happens to the key in the first round, and what's left for the second one? E: what's in a, when we print it?",
    );
}

#[test]
fn swaps_two_cups() {
    expect_lines(
        &["swapped"],
        "Three moves: left goes to the table, right goes to left, and the table goes to right. Use let again, or make left and right mut.",
    );
    assert!(
        body("swapped").matches("String::from").count() == 2,
        "\nMove the two texts, don't write new ones: swapped should have String::from only two times.\n"
    );
    assert!(
        body("swapped").contains("{left}|{right}"),
        "\nLeave the last line as it is, and move the texts before it.\n"
    );
}

#[test]
fn finds_the_longest_word() {
    expect_lines(
        &["longest"],
        "Only move a word into best when it's longer than best: compare the two len() values. kettle is just as long as teapot, so the first one stays.",
    );
}

#[test]
fn challenge_shell_game() {
    expect_lines(
        &["game"],
        "One round is four moves. Start with right and put it on the table. Now right is empty, so middle can go there.",
    );
}
