//! Checks for the Day 7 exercise. Run them from the repo folder:
//!
//!     cargo test -p day007_debug_display
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you printed things.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 11] = [
    "x is 3, y is -2",
    "celsius is 21.456",
    "Point { x: 3, y: -2 }",
    "Point {",
    "    x: 3,",
    "    y: -2,",
    "}",
    "(3, -2)",
    "Temperature { celsius: 21.456 }",
    "21.5°C",
    "[0: 9, 1: 7, 2: 10]",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day007_debug_display"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Line `n` (counting from 1) of standard output, or "(nothing)".
fn line(n: usize) -> String {
    run().lines().nth(n - 1).unwrap_or("(nothing)").to_string()
}

/// Checks that line `n` is exactly what it should be.
fn expect_line(n: usize, hint: &str) {
    let want = EXPECTED[n - 1];
    assert_eq!(line(n), want, "\nLine {n} should be: {want}\n{hint}\n");
}

/// The source code with every comment taken out (text inside "..." is kept).
fn code() -> String {
    let mut out = String::new();
    let mut chars = SOURCE.chars().peekable();
    let mut in_text = false;
    while let Some(c) = chars.next() {
        if in_text {
            out.push(c);
            if c == '\\' {
                out.extend(chars.next());
            } else if c == '"' {
                in_text = false;
            }
        } else if c == '"' {
            in_text = true;
            out.push(c);
        } else if c == '/' && chars.peek() == Some(&'/') {
            while chars.peek().is_some_and(|&n| n != '\n') {
                chars.next();
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut prev = ' ';
            for n in chars.by_ref() {
                if prev == '*' && n == '/' {
                    break;
                }
                prev = n;
            }
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// The code with every space and line break taken out, so spacing never matters.
fn squeezed() -> String {
    code().split_whitespace().collect()
}

/// Your code has an `impl` of this trait for this type.
fn has_impl(trait_name: &str, type_name: &str) -> bool {
    let code = squeezed();
    [
        format!("impl{trait_name}for{type_name}{{"),
        format!("implfmt::{trait_name}for{type_name}{{"),
        format!("implstd::fmt::{trait_name}for{type_name}{{"),
    ]
    .iter()
    .any(|line| code.contains(line.as_str()))
}

/// Checks that a struct gets its Debug from `#[derive(Debug)]`.
fn expect_derive(type_name: &str) {
    let code = squeezed();
    let before = code
        .split(&format!("struct{type_name}{{"))
        .next()
        .unwrap_or_default()
        .to_string();
    // Only the attributes right above the struct count.
    let attributes = before.rsplit(['}', ';']).next().unwrap_or_default();
    assert!(
        attributes.contains("derive(") && attributes.contains("Debug"),
        "\nPut #[derive(Debug)] on the line above struct {type_name}.\n"
    );
}

/// Checks that this text isn't typed into the code by hand.
fn expect_not_typed(text: &str, hint: &str) {
    assert!(!code().contains(text), "\nDon't type {text:?}: {hint}\n");
}

/// Checks that a field is only read once in main (the line that was already there).
fn expect_whole(field: &str, whole: &str) {
    assert!(
        squeezed().matches(field).count() <= 1,
        "\nPrint the whole value, {whole}, and let Display do it. Don't print {field} again.\n"
    );
}

#[test]
fn warm_up_debug_point() {
    expect_line(3, "Put #[derive(Debug)] on the line above struct Point.");
    expect_derive("Point");
}

#[test]
fn pretty_print_point() {
    for n in 4..=7 {
        expect_line(
            n,
            "Pretty print home: a # before the question mark, {home:#?}.",
        );
    }
    assert!(
        code().contains("#?}"),
        "\nUse {{:#?}} to pretty print: Rust should add the lines for you.\n"
    );
}

#[test]
fn display_point() {
    expect_line(
        8,
        "Print home with empty braces, {home}, after you write Display for Point.",
    );
    assert!(
        has_impl("Display", "Point"),
        "\nWrite Display for Point yourself: impl fmt::Display for Point {{ ... }}\n"
    );
    expect_not_typed("3, -2", "write! should use self.x and self.y.");
    expect_whole("home.x", "{home}");
}

#[test]
fn debug_temperature() {
    expect_line(
        9,
        "Print today with {today:?}. Temperature needs a derive, like Point.",
    );
    expect_derive("Temperature");
}

#[test]
fn display_temperature() {
    expect_line(
        10,
        "In Display for Temperature: one decimal is {:.1} (day 6), then °C.",
    );
    assert!(
        has_impl("Display", "Temperature"),
        "\nWrite Display for Temperature yourself: impl fmt::Display for Temperature {{ ... }}\n"
    );
    expect_not_typed("21.5", "let {:.1} round self.celsius for you.");
    expect_whole("today.celsius", "{today}");
}

#[test]
fn challenge_list_with_positions() {
    expect_line(
        11,
        "In Display for List: write the index, a colon and a space before every number.",
    );
    expect_not_typed("0: 9", "write! should use index and number.");
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
