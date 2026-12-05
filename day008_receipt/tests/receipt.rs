//! Checks for the Day 8 exercise. Run them from the repo folder:
//!
//!     cargo test -p day008_receipt
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you built the receipt.
const SOURCE: &str = include_str!("../src/main.rs");

/// The receipt, line by line (standard output).
const RECEIPT: [&str; 7] = [
    "====== BOOK NOOK =======",
    "Rust book          39.99",
    "3 x Pen             4.50",
    "2 x Notebook       11.00",
    "------------------------",
    "Total              55.49",
    "==== See you soon! =====",
];

/// The check for programmers (standard error).
const DEBUG: [&str; 3] = [
    r#"Item { name: "Rust book", price: 39.99 }"#,
    r#"Item { name: "3 x Pen", price: 4.5 }"#,
    r#"Item { name: "2 x Notebook", price: 11.0 }"#,
];

/// Runs the program and returns what it printed: (standard output, standard error).
fn run() -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_day008_receipt"))
        .output()
        .expect("could not run the program");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// Checks that receipt line `n` (counting from 1) is exactly what it should be.
fn expect_line(n: usize, hint: &str) {
    let (stdout, _) = run();
    let got = stdout.lines().nth(n - 1).unwrap_or("(nothing)");
    let want = RECEIPT[n - 1];
    assert_eq!(got, want, "\nLine {n} should be: {want}\n{hint}\n");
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

/// The code of `fn main`, and the code before it (the struct and its Display).
fn split_at_main() -> (String, String) {
    let code = code();
    let at = code.find("fn main").expect("src/main.rs needs a fn main");
    (code[..at].to_string(), code[at..].to_string())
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
fn rows_line_up_in_display() {
    for n in 2..=4 {
        expect_line(
            n,
            "Each item's row comes from your Display: name 16 wide, price 8 wide with 2 decimals.",
        );
    }
    let (display, main) = split_at_main();
    assert!(
        display.contains("16") && display.contains("8.2"),
        "\nPut the widths in Display (in write!), like {{:<16}}{{:>8.2}}, so every row uses them.\n"
    );
    assert!(
        !main.contains(".name"),
        "\nIn main, print each item with {{}} and let Display do the layout: no .name needed.\n"
    );
}

#[test]
fn banner() {
    expect_line(
        1,
        "Before the items: \" BOOK NOOK \" centered in 24, with = as the fill.",
    );
}

#[test]
fn dashes_and_total() {
    expect_line(
        5,
        "24 dashes: an empty value with a dash fill, like {:-<24}.",
    );
    expect_line(
        6,
        "\"Total\" 16 wide, then the sum of the three prices, 8 wide with 2 decimals.",
    );
    let typed = texts().into_iter().find(|t| t.contains("---"));
    assert!(
        typed.is_none(),
        "\nDon't type the dashes: use a dash as the fill. This text has dashes in a row: {:?}\n",
        typed.unwrap_or_default()
    );
}

#[test]
fn goodbye_line() {
    expect_line(
        7,
        "\" See you soon! \" centered in 24, with = as the fill, like the banner.",
    );
    let typed = texts().into_iter().find(|t| t.contains("=="));
    assert!(
        typed.is_none(),
        "\nDon't type the = signs: use = as the fill. This text has them in a row: {:?}\n",
        typed.unwrap_or_default()
    );
}

#[test]
fn receipt_is_seven_clean_lines() {
    let (stdout, _) = run();
    assert!(
        !stdout.contains("Item {"),
        "\nThe Debug check went into the receipt. Print it with eprintln!, not println!.\n"
    );
    let printed = stdout.lines().count();
    assert_eq!(
        printed,
        RECEIPT.len(),
        "\nThe receipt should be exactly {} lines, but it has {printed}.\n",
        RECEIPT.len()
    );
}

#[test]
fn challenge_debug_on_standard_error() {
    let (_, stderr) = run();
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(
        lines, DEBUG,
        "\nPrint every item with {{:?}} to standard error, with eprintln!, in receipt order.\n"
    );
}
