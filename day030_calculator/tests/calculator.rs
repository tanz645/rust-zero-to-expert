//! Checks for Day 30. Run them from the repo folder:
//!
//!     cargo test -p day030_calculator
//!
//! Every test types a few lines, and compares what the calculator prints.
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Starts the program, types `keys` (one line each), and compares everything it prints.
/// Stops it after 5 seconds, so a loop with no way out can't keep the tests waiting.
fn player(keys: &[&str], want: &[&str], hint: &str) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day030_calculator"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("could not run the program");
    let mut keyboard = child.stdin.take().expect("the keyboard is connected");
    // An error here only means that the program ended early. The comparison below shows it.
    let _ = keyboard.write_all((keys.join("\n") + "\n").as_bytes());
    drop(keyboard);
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
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let got: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        got,
        want,
        "\nThis was typed: {}\n\nThe calculator should print:\n{}\n\nbut it printed:\n{}\n\n{hint}\n",
        keys.join(", "),
        want.join("\n"),
        got.join("\n")
    );
}

const NUMBER: &str = "Number?";
const OPERATOR: &str = "+ - * / % c u or q?";

#[test]
fn warm_up() {
    player(
        &["12", "*", "3", "x", "5", "plus", "-", "ten", "6", "q"],
        &[
            NUMBER, OPERATOR, NUMBER, "= 36", OPERATOR, NUMBER, "= 36", OPERATOR, OPERATOR, NUMBER,
            NUMBER, "= 30", OPERATOR, "Bye!",
        ],
        "calculate needs one more arm: for every other character, like x, the total stays the same.",
    );
}

#[test]
fn nobody_divides_by_zero() {
    player(
        &["12", "/", "0", "+", "3", "/", "2", "q"],
        &[
            NUMBER,
            OPERATOR,
            NUMBER,
            "Can't divide by zero",
            "= 12",
            OPERATOR,
            NUMBER,
            "= 15",
            OPERATOR,
            NUMBER,
            "= 7.5",
            OPERATOR,
            "Bye!",
        ],
        "One more arm in calculate, with a guard. It has to come before the other '/' arm.",
    );
}

#[test]
fn finds_the_remainder() {
    player(
        &["17", "%", "5", "%", "0", "q"],
        &[
            NUMBER,
            OPERATOR,
            NUMBER,
            "= 2",
            OPERATOR,
            NUMBER,
            "Can't divide by zero",
            "= 2",
            OPERATOR,
            "Bye!",
        ],
        "17 % 5 is 2. And % 0 gets the same message as / 0.",
    );
}

#[test]
fn clears_the_total() {
    player(
        &["8", "*", "2", "c", "+", "5", "q"],
        &[
            NUMBER, OPERATOR, NUMBER, "= 16", OPERATOR, "= 0", OPERATOR, NUMBER, "= 5", OPERATOR,
            "Bye!",
        ],
        "c doesn't need a number. Set the total to 0, print it, and ask for the next operator.",
    );
}

#[test]
fn challenge_undo() {
    player(
        &["10", "+", "5", "u", "-", "1", "u", "q"],
        &[
            NUMBER, OPERATOR, NUMBER, "= 15", OPERATOR, "= 10", OPERATOR, NUMBER, "= 9", OPERATOR,
            "= 10", OPERATOR, "Bye!",
        ],
        "Keep the old total in a variable of its own, right before you calculate the new one.",
    );
}

#[test]
fn challenge_undo_a_clear() {
    player(
        &["7", "u", "+", "1", "c", "u", "q"],
        &[
            NUMBER, OPERATOR, "= 7", OPERATOR, NUMBER, "= 8", OPERATOR, "= 0", OPERATOR, "= 8",
            OPERATOR, "Bye!",
        ],
        "u with nothing to take back leaves the total alone. And c counts too: u brings the old total back.",
    );
}
