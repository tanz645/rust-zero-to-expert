//! Checks for the Day 41 exercise. Run them from the repo folder:
//!
//!     cargo test -p day041_ref_pattern
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 10] = [
    "letter: see you at 8",
    "still there: Some(\"see you at 8\")",
    "big numbers: 3",
    "louder: Some(\"hey!\")",
    "happy birthday, Bob! You're 30 now.",
    "person: (\"Bob\", 30)",
    "Ada has 12",
    "Bob has 10",
    "Cleo has 10",
    "team: [(\"Ada\", 12), (\"Bob\", 10), (\"Cleo\", 10)]",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day041_ref_pattern"))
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
        &["letter", "still there"],
        "Write ref in front of text, or & in front of letter. Then text only borrows.",
    );
}

#[test]
fn counts_with_a_pattern() {
    expect_lines(
        &["big numbers"],
        "72, 95 and 51 are bigger than 50. The 50 isn't.",
    );
    let code = body("count_big");
    assert!(
        code.contains("for&") && !code.contains("*"),
        "\nThe number is right, but put the & into the pattern: for &n in numbers. Then n is a normal number, without a star.\n"
    );
}

#[test]
fn makes_it_louder() {
    expect_lines(
        &["louder"],
        "With ref mut text, you may change the text in the box: text.push('!'). The word has to be mut, too.",
    );
}

#[test]
fn celebrates() {
    expect_lines(
        &["happy", "person"],
        "let (ref name, ref mut age) = person; and then *age += 1; The person has to be mut, too.",
    );
}

#[test]
fn challenge_helps_the_team() {
    expect_lines(
        &["Ada has", "Bob has", "Cleo has", "team"],
        "Loop over &mut team with the pattern (name, points). Then points is a reference, so write *points.",
    );
}

#[test]
fn no_clones_needed() {
    for name in ["warm_up", "louder", "birthday", "help_the_team"] {
        assert!(
            !body(name).contains("clone"),
            "\n{name} works, but you don't need a clone: only borrow what's in the box.\n"
        );
    }
}
