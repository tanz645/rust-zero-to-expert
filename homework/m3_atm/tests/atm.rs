//! Checks for the Module 3 homework. Run them from the repo folder:
//!
//!     cargo test -p m3_atm
//!
//! Every test is one customer: it types a few lines, and compares what the ATM prints.
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

const WELCOME: [&str; 2] = [
    "=== RUST BANK ===",
    "1 balance · 2 deposit · 3 withdraw · 4 quit",
];

/// Starts the ATM, types `keys` (one line each), and checks everything it prints after the welcome.
/// Stops it after 5 seconds, so a loop with no way out can't keep the tests waiting.
fn customer(keys: &[&str], want: &[&str], hint: &str) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_m3_atm"))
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
    let all: Vec<&str> = WELCOME.iter().chain(want).copied().collect();
    assert_eq!(
        got,
        all,
        "\nThe customer typed: {}\n\nThe ATM should print:\n{}\n\nbut it printed:\n{}\n\n{hint}\n",
        keys.join(", "),
        all.join("\n"),
        got.join("\n")
    );
}

#[test]
fn balance_and_quit() {
    customer(
        &["1", "4", "1"],
        &["Balance: 100", "Goodbye!"],
        "Choice 1 prints the balance. Choice 4 says goodbye, and leaves the loop: nothing after it counts.",
    );
}

#[test]
fn wrong_choices() {
    let again = "Please choose 1, 2, 3 or 4";
    customer(
        &["9", "hello", "0", "", "1", "4"],
        &[again, again, again, again, "Balance: 100", "Goodbye!"],
        "Any other number, and any text that isn't a number, gets the same answer.",
    );
}

#[test]
fn deposits() {
    customer(
        &["2", "50", "2", "7", "1", "4"],
        &[
            "Deposit how much?",
            "Balance: 150",
            "Deposit how much?",
            "Balance: 157",
            "Balance: 157",
            "Goodbye!",
        ],
        "Ask, read the next line, add it to the balance, and print the new balance.",
    );
}

#[test]
fn withdrawals() {
    customer(
        &["3", "40", "3", "80", "3", "60", "3", "20", "4"],
        &[
            "Withdraw how much?",
            "Balance: 60",
            "Withdraw how much?",
            "Not enough money",
            "Withdraw how much?",
            "Balance: 0",
            "Withdraw how much?",
            "Not enough money",
            "Goodbye!",
        ],
        "Use checked_sub. When there isn't enough money, the balance stays the same.",
    );
}

#[test]
fn amounts_that_are_refused() {
    let whole = "Please type a whole number";
    customer(
        &[
            "2",
            "lots",
            "3",
            "-20",
            "2",
            "0",
            "3",
            "0",
            "3",
            "30",
            "3",
            "130",
            "2",
            "4294967295",
            "1",
            "4",
        ],
        &[
            "Deposit how much?",
            whole,
            "Withdraw how much?",
            whole,
            "Deposit how much?",
            "Nothing to do",
            "Withdraw how much?",
            "Nothing to do",
            "Withdraw how much?",
            "Only 20, 40, 60 and so on",
            "Withdraw how much?",
            "Only 20, 40, 60 and so on",
            "Deposit how much?",
            "That's too much money",
            "Balance: 100",
            "Goodbye!",
        ],
        "Check the amount before you touch the balance: a number, not 0, and for a withdrawal, a multiple of 20.",
    );
}

#[test]
fn stops_when_the_input_ends() {
    customer(
        &["1", "2"],
        &["Balance: 100", "Deposit how much?"],
        "When there's no next line, leave the loop:  let Some(Ok(text)) = lines.next() else { break };",
    );
}
