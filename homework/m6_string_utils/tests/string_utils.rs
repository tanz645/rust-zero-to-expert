//! Checks for the Module 6 homework. Run them from the repo folder:
//!
//!     cargo test -p m6_string_utils

use std::process::Command;

/// Runs the program, and compares all lines that start with `name`.
fn check(name: &str, want: &[&str], hint: &str) {
    let out = Command::new(env!("CARGO_BIN_EXE_m6_string_utils"))
        .output()
        .expect("could not run the program");
    assert!(
        out.status.success(),
        "\n\nYour program stopped too early:\n{}\n",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let start = format!("{name}: ");
    let got: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix(start.as_str()))
        .collect();
    assert_eq!(
        got, want,
        "\n\n{name}: left is your answer, right is the goal.\nHint: {hint}\n"
    );
}

#[test]
fn capitalizes_a_word() {
    check(
        "capitalize",
        &["[Ferris]", "[A]", "[IPhone]", "[]"],
        "Two windows: word[..1] is the first letter, and &word[1..] is the rest. An empty word has no first letter, so check that before.",
    );
}

#[test]
fn makes_a_title() {
    check(
        "title",
        &["[The Little Crab]", "[Learn Rust]"],
        "Use capitalize for every word from split_whitespace. A space only goes in front of a word if there's already a word.",
    );
}

#[test]
fn reverses_the_words() {
    check(
        "reverse",
        &["[three two one]", "[crab]", "[it do can you]"],
        "split_whitespace() can go backwards, too: put .rev() behind it.",
    );
}

#[test]
fn checks_palindromes() {
    check(
        "palindrome",
        &["true", "false", "true"],
        "Turn the text around like in the Day 42 video, and compare.",
    );
}

#[test]
fn finds_the_hidden_palindrome() {
    check(
        "hidden",
        &["[anana]", "[racecar]", "[abba]", "[r]"],
        "Two loops: one for the start of the window, and one for its end. Remember the longest window that is a palindrome.",
    );
}

#[test]
fn without_a_clone() {
    let code = include_str!("../src/main.rs");
    let code: String = code
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect();
    for word in [".clone()", ".to_string()", ".to_owned()", "String::from("] {
        assert!(
            !code.contains(word),
            "\n\nThere's a {word} in your code. Borrow the text, and only build a new String if the letters change.\n"
        );
    }
    assert!(
        code.contains("fn longest_palindrome(text: &str) -> &str"),
        "\n\nlongest_palindrome should give back a window: &str.\n"
    );
}
