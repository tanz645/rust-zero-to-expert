//! Checks for the Day 23 exercise. Run them from the repo folder:
//!
//!     cargo test -p day023_match_guards
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 17] = [
    "0 is zero",
    "battery 0: empty",
    "battery 25: low",
    "battery 50: okay",
    "battery 75: okay",
    "battery 100: full",
    "15 points: passed",
    "sides 3, 3, 3: all sides equal",
    "sides 3, 3, 4: two sides equal",
    "sides 3, 3, 5: two sides equal",
    "sides 3, 3, 6: not a triangle",
    "sides 3, 3, 7: not a triangle",
    "sides 3, 4, 3: two sides equal",
    "sides 3, 4, 4: two sides equal",
    "sides 3, 4, 5: no sides equal",
    "sides 3, 4, 6: no sides equal",
    "sides 3, 4, 7: not a triangle",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day023_match_guards"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks the lines that start with one of `starts`, in order.
/// Other tasks can be unfinished: each test looks only at its own lines.
fn expect_lines(starts: &[&str], hint: &str) {
    let ours = |line: &&str| starts.iter().any(|start| line.starts_with(start));
    let stdout = run();
    let got: Vec<&str> = stdout.lines().filter(ours).collect();
    let want: Vec<&str> = EXPECTED.into_iter().filter(ours).collect();
    assert_eq!(
        got,
        want,
        "\nIt should print:\n{}\n\nbut it printed:\n{}\n\n{hint}\n",
        want.join("\n"),
        got.join("\n")
    );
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

/// The part of `code()` between `start` and the next `end`, or nothing if `start` isn't there.
fn between(start: &str, end: &str) -> String {
    let code = code();
    let rest = code.split_once(start).map_or("", |(_, rest)| rest);
    rest.split(end).next().unwrap_or("").to_string()
}

#[test]
fn warm_up() {
    expect_lines(&["0 is"], "Add a last arm without a guard:  _ => \"zero\",");
}

#[test]
fn battery_levels() {
    expect_lines(
        &["battery"],
        "Use  let state = match battery { 0 => \"empty\", ... };",
    );
    assert!(
        between("matchbattery{", "}").contains("if"),
        "\nMatch on battery, and use a guard for low:  b if b < 30 => \"low\",\n"
    );
}

#[test]
fn quiz_points() {
    expect_lines(
        &["15 points", "? points", "not a score"],
        "Use  match 8 + 7 { s @ 0..=9 => println!(...), ... }",
    );
    assert!(
        code().contains("match8+7{") && code().contains("@10..=17"),
        "\nMatch on 8 + 7, and keep the points with an @:  s @ 10..=17 => ...\n"
    );
}

#[test]
fn challenge_triangles() {
    expect_lines(
        &["sides"],
        "Check \"not a triangle\" first, then all three sides, then two. The last arm takes the rest.",
    );
}

#[test]
fn challenge_matches_a_tuple_with_guards() {
    assert!(
        between("match(a,b,c){", "};").contains(")if"),
        "\nMatch on all three sides, with guards:  match (a, b, c) {{ (a, b, c) if a + b <= c => ... }}\n"
    );
}

#[test]
fn prints_every_line_in_order() {
    let stdout = run();
    let got: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        got,
        EXPECTED,
        "\nThe finished program prints exactly {} lines, in the order of the tasks.\n",
        EXPECTED.len()
    );
}
