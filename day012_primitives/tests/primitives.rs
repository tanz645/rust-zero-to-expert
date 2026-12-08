//! Checks for the Day 12 exercise. Run them from the repo folder:
//!
//!     cargo test -p day012_primitives
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 6] = [
    "20 °C = 68 °F",
    "98.6 °F = 37.0 °C",
    "23.5 °C, raining: false, picnic: true",
    "grade: A, top grade: true",
    "read 100, write 010, run 001",
    "perms: 101, can run: true",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day012_primitives"))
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
        "If it doesn't compile: an integer can't be multiplied by a float. Write celsius as 20.0",
    );
    assert!(
        code().contains("*9.0/5.0+32.0"),
        "\nKeep the sum  * 9.0 / 5.0 + 32.0:  change celsius, not the sum.\n"
    );
}

#[test]
fn body_temperature() {
    expect_line(
        2,
        "Work it out with  (body_f - 32.0) * 5.0 / 9.0,  and print it with {body_c:.1}",
    );
    let code = code();
    assert!(
        code.contains("body_f-32.0"),
        "\nWork it out from body_f: subtract 32.0, times 5.0, divided by 9.0. Don't type the answer.\n"
    );
    assert!(
        code.contains(":.1}"),
        "\nPrint body_c with one digit after the point:  {{body_c:.1}}\n"
    );
}

#[test]
fn picnic_bool() {
    expect_line(
        3,
        "picnic is true when today is warmer than 20.0 and it's not raining.",
    );
    let code = code();
    assert!(
        code.contains("today>20.0") && code.contains("&&") && code.contains("!raining"),
        "\nWork picnic out with  today > 20.0 && !raining.  Don't just write true.\n"
    );
}

#[test]
fn grade_is_a_char() {
    expect_line(4, "top is true when the grade is 'A'.");
    let code = code();
    assert!(
        code.contains("grade='A'"),
        "\nA char goes in single quotes:  let grade = 'A';  Double quotes make a string.\n"
    );
    assert!(
        code.contains("grade=='A'"),
        "\nWork top out by comparing:  grade == 'A'.  Don't just write true.\n"
    );
}

#[test]
fn challenge_permissions() {
    expect_line(5, "Keep the read, write and run line as it is.");
    expect_line(
        6,
        "perms is read | run (101). It can run if  perms & run  isn't 0.",
    );
    let code = code();
    assert!(
        code.contains("read|run") || code.contains("run|read"),
        "\nJoin the bits with a bar:  let perms = read | run;\n"
    );
    assert!(
        code.contains("perms&run") || code.contains("run&perms"),
        "\nTest for run with an ampersand:  (perms & run) != 0\n"
    );
}

#[test]
fn prints_six_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
