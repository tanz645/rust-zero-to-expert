//! Checks for the Module 4 homework. Run them from the repo folder:
//!
//!     cargo test -p m4_converter
//!
//! Every test types a few lines, and compares what the converter prints.
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::io::Write;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// Starts the program, types `keys` (one line each), and compares everything it prints.
/// Stops it after 5 seconds, so a loop with no way out can't keep the tests waiting.
fn user(keys: &[&str], want: &[&str], hint: &str) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_m4_converter"))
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
        "\nThis was typed: {}\n\nThe converter should print:\n{}\n\nbut it printed:\n{}\n\n{hint}\n",
        keys.join(", "),
        want.join("\n"),
        got.join("\n")
    );
}

#[test]
fn quits() {
    user(
        &["3", "1"],
        &[
            "=== NUMBER CONVERTER ===",
            "1 from decimal · 2 from binary · 3 quit",
            "Bye!",
        ],
        "Choice 3 says bye, and leaves the loop: nothing after it counts. Delete the last three lines from the starter.",
    );
}

#[test]
fn wrong_choices() {
    user(
        &["7", "hello", "", "3"],
        &[
            "=== NUMBER CONVERTER ===",
            "1 from decimal · 2 from binary · 3 quit",
            "Please choose 1, 2 or 3",
            "Please choose 1, 2 or 3",
            "Please choose 1, 2 or 3",
            "Bye!",
        ],
        "Any other number, and any text, gets the same answer.",
    );
}

#[test]
fn from_decimal() {
    user(
        &["1", "42", "1", "255", "1", "0", "3"],
        &[
            "=== NUMBER CONVERTER ===",
            "1 from decimal · 2 from binary · 3 quit",
            "Decimal number?",
            "binary 101010, hex 2a",
            "Decimal number?",
            "binary 11111111, hex ff",
            "Decimal number?",
            "binary 0, hex 0",
            "Bye!",
        ],
        "Print the same number in two ways: {number:b} and {number:x}.",
    );
}

#[test]
fn from_binary() {
    user(
        &["2", "101", "2", "101010", "2", "11111111", "2", "0", "3"],
        &[
            "=== NUMBER CONVERTER ===",
            "1 from decimal · 2 from binary · 3 quit",
            "Binary number?",
            "decimal 5",
            "Binary number?",
            "decimal 42",
            "Binary number?",
            "decimal 255",
            "Binary number?",
            "decimal 0",
            "Bye!",
        ],
        "Take the digits from the end with % 10 and / 10. The first one is worth 1, the next one 2, then 4, 8 and 16.",
    );
}

#[test]
fn wrong_numbers() {
    user(
        &[
            "1", "ten", "1", "-5", "2", "102", "2", "2101", "2", "hi", "2", "1001", "3",
        ],
        &[
            "=== NUMBER CONVERTER ===",
            "1 from decimal · 2 from binary · 3 quit",
            "Decimal number?",
            "Please type a whole number",
            "Decimal number?",
            "Please type a whole number",
            "Binary number?",
            "Please type only 0 and 1",
            "Binary number?",
            "Please type only 0 and 1",
            "Binary number?",
            "Please type only 0 and 1",
            "Binary number?",
            "decimal 9",
            "Bye!",
        ],
        "Check every digit in is_binary: one digit that isn't 0 or 1 is enough for false.",
    );
}

#[test]
fn big_numbers() {
    user(
        &["1", "4294967296", "2", "1111111111111111111", "3"],
        &[
            "=== NUMBER CONVERTER ===",
            "1 from decimal · 2 from binary · 3 quit",
            "Decimal number?",
            "binary 100000000000000000000000000000000, hex 100000000",
            "Binary number?",
            "decimal 524287",
            "Bye!",
        ],
        "4294967296 doesn't fit in a u32, so use u64.",
    );
}
