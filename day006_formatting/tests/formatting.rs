//! Checks for the Day 6 exercise. Run them from the repo folder:
//!
//!     cargo test -p day006_formatting
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you formatted things.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 10] = [
    "======== ORDER =========",
    "Day 006",
    "Item         Qty   Price",
    "Sticker        3    1.50",
    "T-shirt        1   19.99",
    "Ferris plush   2   12.00",
    "------------------------",
    "Total              48.49",
    "42 = 0b101010 = 0o52 = 0x2a",
    "#FF7A3D",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day006_formatting"))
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

/// Every piece of text in quotes in your code (comments left out).
fn texts() -> Vec<String> {
    let code = code();
    let mut found = Vec::new();
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        if c != '"' {
            continue;
        }
        let mut text = String::new();
        while let Some(n) = chars.next() {
            match n {
                '\\' => text.extend(chars.next()),
                '"' => break,
                _ => text.push(n),
            }
        }
        found.push(text);
    }
    found
}

#[test]
fn warm_up_banner() {
    expect_line(
        1,
        "The banner is \" ORDER \" centered in 24 characters, with = as the fill: {:=^width$}.",
    );
}

#[test]
fn day_padded_with_zeros() {
    expect_line(2, "Pad the day number with zeros: {day:03}.");
    assert!(
        !code().contains("006"),
        "\nDon't type 006: let a zero-padded width do it, like {{day:03}}.\n"
    );
}

#[test]
fn order_table_lines_up() {
    for n in 3..=6 {
        expect_line(n, "Name {:<12} · quantity {:>4} · price {:>8.2}.");
    }
    let typed = texts().into_iter().find(|t| t.contains("   "));
    assert!(
        typed.is_none(),
        "\nLine things up with widths, not typed spaces. This text has spaces in a row: {:?}\n",
        typed.unwrap_or_default()
    );
}

#[test]
fn dashes_and_total() {
    expect_line(
        7,
        "24 dashes: an empty value with a dash fill, like {:-<width$}.",
    );
    expect_line(8, "\"Total\" {:<16}, then the total {:>8.2}.");
    let typed = texts().into_iter().find(|t| t.contains("---"));
    assert!(
        typed.is_none(),
        "\nDon't type the dashes: use a dash as the fill. This text has dashes in a row: {:?}\n",
        typed.unwrap_or_default()
    );
}

#[test]
fn number_bases() {
    expect_line(
        9,
        "One value, four ways: {0}, {0:#b}, {0:#o} and {0:#x}. The # adds the 0b, 0o and 0x.",
    );
    let code = code();
    for spec in ["#b", "#o", "#x"] {
        assert!(
            code.contains(spec),
            "\nUse {spec} to print the prefix: Rust should add it for you.\n"
        );
    }
}

#[test]
fn challenge_hex_colour() {
    expect_line(
        10,
        "Each of red, green and blue as 2 uppercase hex digits: {:02X}.",
    );
    assert!(
        !code().contains("FF7A3D"),
        "\nDon't type FF7A3D: print the three numbers in hex with {{:02X}}.\n"
    );
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
