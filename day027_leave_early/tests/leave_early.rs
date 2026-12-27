//! Checks for the Day 27 exercise. Run them from the repo folder:
//!
//!     cargo test -p day027_leave_early
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 17] = [
    "Monday: open 9 hours",
    "Saturday: open 4 hours",
    "8: half is 4",
    "7: can't be halved",
    "age 30, 5 seats: 12",
    "age 3, 5 seats: 0",
    "age 30, 0 seats: -1",
    "time 23:59? true",
    "time 24:00? false",
    "time 12:60? false",
    "time -1:30? false",
    "13 is divided by 13",
    "14 is divided by 2",
    "15 is divided by 3",
    "16 is divided by 2",
    "17 is divided by 17",
    "49 is divided by 7",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day027_leave_early"))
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
    assert!(
        body("no_such_day").contains("->!{panic!("),
        "\nKeep the -> ! and stop the program inside:  panic!(\"There is no day {{day}}\");\n"
    );
    expect_lines(&["open "], "Change only the function no_such_day.");
}

#[test]
fn half_or_leave() {
    expect_lines(
        &["8: ", "7: "],
        "When n % 2 isn't 0, print that it can't be halved, and leave.",
    );
    let half = body("half");
    assert!(
        half.contains("return;") && !half.contains("else"),
        "\nLeave the function early with  return;  and use no else.\n"
    );
}

#[test]
fn flat_ticket() {
    expect_lines(
        &["age "],
        "The prices don't change: 12, free under 6, and -1 when there are no seats left.",
    );
    let ticket = body("ticket");
    assert!(
        ticket.contains("return") && !ticket.contains("else"),
        "\nMake ticket flat: ask what's wrong first, leave with return, and use no else.\n"
    );
}

#[test]
fn ticket_has_docs() {
    let lines: Vec<&str> = SOURCE.lines().map(str::trim).collect();
    let at = lines.iter().position(|line| line.starts_with("fn ticket("));
    let above = at.map_or("", |at| lines[at - 1]);
    let text = above.strip_prefix("///").unwrap_or("");
    assert!(
        text.trim().len() >= 10,
        "\nWrite a sentence with three slashes on the line right above  fn ticket\n"
    );
}

#[test]
fn is_it_a_real_time() {
    expect_lines(
        &["time "],
        "Check four things: hours below 0, hours above 23, minutes below 0, minutes above 59.",
    );
    assert!(
        body("real_time").contains("returnfalse;"),
        "\nWhen something is wrong, leave early with  return false;\n"
    );
}

#[test]
fn challenge_smallest_divisor() {
    expect_lines(
        &["is divided by"],
        "Try 2, then 3, then 4. The first one that divides n is the answer. No one? Then it's n.",
    );
    assert!(
        body("smallest_divisor").contains("return"),
        "\nLeave the loop and the function as soon as you find it, with return.\n"
    );
}
