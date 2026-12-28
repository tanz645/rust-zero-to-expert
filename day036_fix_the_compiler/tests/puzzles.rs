//! Checks for the Day 36 exercise. Run them from the repo folder:
//!
//!     cargo test -p day036_fix_the_compiler
//!
//! They can only run when all five puzzles compile. Until then, work on one puzzle at a time:
//!
//!     cargo run -p day036_fix_the_compiler --bin puzzle06
//!
//! Don't change this file. Change the puzzles in `src/bin` until every test passes.

use std::process::Command;

/// Runs one puzzle and compares every line it prints.
fn expect_output(program: &str, expected: &[&str], hint: &str) {
    let out = Command::new(program)
        .output()
        .expect("could not run the puzzle");
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines == expected,
        "\n\nIt should print:\n  {}\nbut it prints:\n  {}\nHint: {hint}\n",
        expected.join("\n  "),
        lines.join("\n  ")
    );
}

/// Counts the clones in a puzzle. Comments don't count.
fn clones(source: &str) -> usize {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| line.matches("clone").count())
        .sum()
}

#[test]
fn puzzle_06_warm_up() {
    expect_output(
        env!("CARGO_BIN_EXE_puzzle06"),
        &["I wrote: hello", "sent: hello"],
        "Look at the message first, and move it after that.",
    );
    assert!(
        clones(include_str!("../src/bin/puzzle06.rs")) == 0,
        "\nIt works, but you don't need a clone here: change the order of the lines.\n"
    );
}

#[test]
fn puzzle_07_the_cook() {
    expect_output(
        env!("CARGO_BIN_EXE_puzzle07"),
        &["the cook makes: soup", "the bill for Ada: soup, 9"],
        "Only the dish is needed twice.",
    );
    assert!(
        clones(include_str!("../src/bin/puzzle07.rs")) <= 1,
        "\nIt works, but one clone is enough: only the dish is needed twice.\n"
    );
}

#[test]
fn puzzle_08_the_team() {
    expect_output(
        env!("CARGO_BIN_EXE_puzzle08"),
        &["Ada is here", "Bob is here", "Ada plays first"],
        "Save the first name in its own variable before the loop starts.",
    );
    let source = include_str!("../src/bin/puzzle08.rs");
    assert!(
        clones(source) <= 1 && !source.contains("team.clone()"),
        "\nIt works, but that copies the whole team. You only need one name.\n"
    );
}

#[test]
fn puzzle_09_the_gift() {
    expect_output(
        env!("CARGO_BIN_EXE_puzzle09"),
        &["day 1", "day 2", "for you: a book"],
        "After the gift is gone, leave the loop.",
    );
    assert!(
        clones(include_str!("../src/bin/puzzle09.rs")) == 0,
        "\nIt works, but there's only one gift, so don't clone it.\n"
    );
}

#[test]
fn puzzle_10_the_points() {
    expect_output(
        env!("CARGO_BIN_EXE_puzzle10"),
        &["Ada: 2", "Bob: 1", "the winner is Ada"],
        "win gives the player back. Catch it every time, so the new points aren't lost.",
    );
}

#[test]
fn puzzle_10_without_a_clone() {
    assert!(
        clones(include_str!("../src/bin/puzzle10.rs")) == 0,
        "\nIt works, but try it without a clone: show can give the player back, too.\n"
    );
}
