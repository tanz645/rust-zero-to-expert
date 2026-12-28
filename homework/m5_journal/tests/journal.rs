//! Checks for the Module 5 homework. Run them from the repo folder:
//!
//!     cargo test -p m5_journal
//!
//! The answers are in this file, so don't read it before you have drawn all ten snippets!

use std::process::Command;

/// Compares both answers for one snippet, without telling you the right ones.
fn check(snippet: i32, owner: &str, texts: i32, hint: &str) {
    let out = Command::new(env!("CARGO_BIN_EXE_m5_journal"))
        .output()
        .expect("could not run the program");
    let text = String::from_utf8_lossy(&out.stdout);
    let has = |line: String| text.lines().any(|l| l == line);
    assert!(
        has(format!("snippet {snippet}, owner: {owner}")),
        "\n\nSnippet {snippet}: somebody else owns the text.\nHint: {hint}\n"
    );
    assert!(
        has(format!("snippet {snippet}, texts: {texts}")),
        "\n\nSnippet {snippet}: the owner is right! But count the texts on the heap again.\nHint: {hint}\n"
    );
}

#[test]
fn snippet_01() {
    check(
        1,
        "b",
        1,
        "let b = a; hands over the key. No letters are copied. (Day 32)",
    );
}

#[test]
fn snippet_02() {
    check(
        2,
        "a",
        2,
        "clone makes a second text, with its own key. (Day 33)",
    );
}

#[test]
fn snippet_03() {
    check(
        3,
        "text",
        1,
        "The call is a move, from main into the function. (Day 35)",
    );
}

#[test]
fn snippet_04() {
    check(
        4,
        "nobody",
        0,
        "keep has no arrow. So what happens at its closing brace? (Day 34)",
    );
}

#[test]
fn snippet_05() {
    check(
        5,
        "mine",
        1,
        "The text comes back. Which variable catches it? (Day 35)",
    );
}

#[test]
fn snippet_06() {
    check(
        6,
        "nobody",
        0,
        "guest is the last owner. How long does guest live? (Days 10 and 34)",
    );
}

#[test]
fn snippet_07() {
    check(
        7,
        "best",
        1,
        "When best gets a new value, nobody owns the old one any more. (Day 34)",
    );
}

#[test]
fn snippet_08() {
    check(
        8,
        "b",
        1,
        "First there are two texts. Then one of them leaves early. (Days 33 and 34)",
    );
}

#[test]
fn snippet_09() {
    check(
        9,
        "tag",
        2,
        "Only the name moves. The food stays in the pet, so count both. (Day 35)",
    );
}

#[test]
fn snippet_10() {
    check(
        10,
        "c",
        2,
        "The second let a is a new variable. Follow the tea, not the name. (Days 10 and 32)",
    );
}
