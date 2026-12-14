//! Checks for the Day 16 exercise. Run them from the repo folder:
//!
//!     cargo test -p day016_constants
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 5] = [
    "pack price: 5",
    "version: 3",
    "seconds per day: 86400",
    "credits left: 90",
    "4 log files, budget: 1000 MB",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day016_constants"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks that line `n` (counting from 1) is exactly what it should be.
fn expect_line(n: usize, hint: &str) {
    let want = EXPECTED[n - 1];
    let stdout = run();
    let got = stdout.lines().nth(n - 1).unwrap_or("(nothing)");
    assert_eq!(got, want, "\nLine {n} should be: {want}\n{hint}\n");
}

/// The source code with every comment taken out, and no spaces or line breaks.
fn code() -> String {
    SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<String>()
        .split_whitespace()
        .collect()
}

#[test]
fn warm_up() {
    expect_line(
        1,
        "If it doesn't compile: a const always needs its type.  const PACK_PRICE: u32 = 5;",
    );
    assert!(
        code().contains("constPACK_PRICE:u32=5;"),
        "\nGive the const its type, u32:  const PACK_PRICE: u32 = 5;\n"
    );
}

#[test]
fn version_is_a_static() {
    expect_line(2, "Print the static:  println!(\"version: {VERSION}\");");
    let code = code();
    assert!(
        code.contains("staticVERSION:u32=3;"),
        "\nAbove fn main, make it a static:  static VERSION: u32 = 3;\n"
    );
    assert!(
        !code.contains("letversion"),
        "\nThe version is a static now. Remove  let version = 3;  from main.\n"
    );
}

#[test]
fn seconds_per_day() {
    expect_line(3, "A day has 24 hours, of 60 minutes, of 60 seconds.");
    let code = code();
    assert!(
        code.contains("SECONDS_PER_DAY:u32=24*60*60;")
            || code.contains("SECONDS_PER_DAY:u32=60*60*24;"),
        "\nLet Rust work it out:  const SECONDS_PER_DAY: u32 = 24 * 60 * 60;  Don't type 86400.\n"
    );
}

#[test]
fn credits_in_a_let_mut() {
    expect_line(4, "100 credits, minus 2 packs of 5.");
    let code = code();
    assert!(
        code.contains("letmutcredits=START_CREDITS;"),
        "\nStart from the const, in a box you can change:  let mut credits = START_CREDITS;\n"
    );
    let pays = ["credits-=", "credits=credits-"].iter().any(|start| {
        code.contains(&format!("{start}2*PACK_PRICE;"))
            || code.contains(&format!("{start}PACK_PRICE*2;"))
    });
    assert!(
        pays,
        "\nTake off 2 packs:  credits -= 2 * PACK_PRICE;  Don't type 90.\n"
    );
}

#[test]
fn challenge_log_budget() {
    expect_line(
        5,
        "4 files of 250 MB. Use LOG_FILES for the array length and the budget.",
    );
    let code = code();
    assert!(
        code.contains("constLOG_FILES:usize=4;"),
        "\nAt the top:  const LOG_FILES: usize = 4;\n"
    );
    assert!(
        code.contains("[0;LOG_FILES]"),
        "\nUse the const as the array length:  let sizes = [0; LOG_FILES];\n"
    );
    assert!(
        code.contains("LOG_FILESasu64"),
        "\nLOG_FILES is a usize and MB_PER_FILE a u64. Cast first:  LOG_FILES as u64 * MB_PER_FILE\n"
    );
}

#[test]
fn prints_five_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
