//! Checks for the Day 39 exercise. Run them from the repo folder:
//!
//!     cargo test -p day039_read_errors
//!
//! They can only run when all five programs compile. Until then, work on one at a time:
//!
//!     cargo run -p day039_read_errors --bin fix1
//!
//! Don't change this file. Change the programs in `src/bin` until every test passes.

use std::process::Command;

/// Runs one program and compares every line it prints.
fn expect_output(program: &str, expected: &[&str], hint: &str) {
    let out = Command::new(program)
        .output()
        .expect("could not run the program");
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines == expected,
        "\n\nIt should print:\n  {}\nbut it prints:\n  {}\nHint: {hint}\n",
        expected.join("\n  "),
        lines.join("\n  ")
    );
}

/// The program without its comments and spaces.
fn code(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| line.split_whitespace())
        .collect()
}

#[test]
fn fix_1_the_display() {
    expect_output(
        env!("CARGO_BIN_EXE_fix1"),
        &["display: 20", "now: 25"],
        "The display shows its number first. Then the temperature changes.",
    );
}

#[test]
fn fix_2_the_cake() {
    expect_output(
        env!("CARGO_BIN_EXE_fix2"),
        &["a photo of the chocolate cake", "eating the chocolate cake"],
        "First look at the photo, then eat the cake.",
    );
}

#[test]
fn fix_3_the_winner() {
    expect_output(
        env!("CARGO_BIN_EXE_fix3"),
        &["the winner is Ada"],
        "The name has to live as long as the winner needs it.",
    );
}

#[test]
fn fix_4_two_boxes() {
    expect_output(
        env!("CARGO_BIN_EXE_fix4"),
        &["first: milk", "second: eggs!"],
        "Finish with the first box before you change the second one.",
    );
}

#[test]
fn fix_5_the_books() {
    expect_output(
        env!("CARGO_BIN_EXE_fix5"),
        &[
            "reading Dune",
            "reading Emma",
            "Dune has 599 pages left",
            "for you: Dune",
        ],
        "Compare the lines from top to bottom. Read, tear out, print, and give it away at the very end.",
    );
}

#[test]
fn no_clones_anywhere() {
    let all = [
        include_str!("../src/bin/fix1.rs"),
        include_str!("../src/bin/fix2.rs"),
        include_str!("../src/bin/fix3.rs"),
        include_str!("../src/bin/fix4.rs"),
        include_str!("../src/bin/fix5.rs"),
    ];
    for source in all {
        assert!(
            !code(source).contains("clone"),
            "\nIt works, but you don't need a clone today. Read the error again: loan, problem, last use.\n"
        );
    }
}
