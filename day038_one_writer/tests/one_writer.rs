//! Checks for the Day 38 exercise. Run them from the repo folder:
//!
//!     cargo test -p day038_one_writer
//!
//! They can only run when all five programs compile. Until then, work on one at a time:
//!
//!     cargo run -p day038_one_writer --bin fix1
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
fn fix_1_warm_up() {
    expect_output(
        env!("CARGO_BIN_EXE_fix1"),
        &["before: Hi", "after: Hi!"],
        "First the reader reads, and then the text changes.",
    );
}

#[test]
fn fix_2_two_writers() {
    expect_output(
        env!("CARGO_BIN_EXE_fix2"),
        &["3 points"],
        "Ada writes first. When she's done, Bob gets the board.",
    );
    let source = code(include_str!("../src/bin/fix2.rs"));
    assert!(
        source.contains("letada=&mutboard;") && source.contains("letbob=&mutboard;"),
        "\nIt works, but let both of them write: Ada and Bob each get a &mut board.\n"
    );
}

#[test]
fn fix_3_a_cup() {
    expect_output(
        env!("CARGO_BIN_EXE_fix3"),
        &["the cup is 100 percent full"],
        "The owner, the call and the function all need a mut.",
    );
    assert!(
        code(include_str!("../src/bin/fix3.rs")).contains("fnrefill(cup:&mutCup)"),
        "\nIt works, but let refill borrow the cup: fn refill(cup: &mut Cup)\n"
    );
}

#[test]
fn fix_4_the_old_number() {
    expect_output(
        env!("CARGO_BIN_EXE_fix4"),
        &["10 + 5 = 15"],
        "Copy the number before it changes.",
    );
}

#[test]
fn fix_5_a_small_bank() {
    expect_output(
        env!("CARGO_BIN_EXE_fix5"),
        &["Ada has 100", "Ada has 70", "Bob has 50"],
        "The first line shows Ada's money before she sends it.",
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
            "\nIt works, but you don't need a clone today: only a better order.\n"
        );
    }
}
