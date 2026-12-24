//! Checks for the Day 22 exercise. Run them from the repo folder:
//!
//!     cargo test -p day022_match
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 17] = [
    "place 4: no medal",
    "100: information",
    "200: success",
    "300: redirect",
    "400: client error",
    "500: server error",
    "600: not a status code",
    "Y means yes",
    "you 1, me 1: a draw",
    "you 1, me 2: I win",
    "you 1, me 3: you win",
    "you 2, me 1: you win",
    "you 2, me 2: a draw",
    "you 2, me 3: I win",
    "you 3, me 1: I win",
    "you 3, me 2: you win",
    "you 3, me 3: a draw",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day022_match"))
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

#[test]
fn warm_up() {
    expect_lines(
        &["place"],
        "Add a last arm to the match:  _ => \"no medal\",",
    );
    let code = code();
    assert!(
        code.find("_=>\"nomedal\"") > code.find("3=>\"bronze\""),
        "\nPut the _ arm last. It takes everything, so no arm below it can ever run.\n"
    );
}

#[test]
fn status_codes() {
    expect_lines(
        &["100", "200", "300", "400", "500", "600"],
        "Use  let meaning = match code { 100..=199 => \"information\", ... };",
    );
    assert!(
        code().contains("matchcode{") && code().contains("400..=499"),
        "\nMatch on code, with a range for each kind:  400..=499 => \"client error\",\n"
    );
}

#[test]
fn yes_or_no() {
    expect_lines(
        &["Y means"],
        "Use  let answer = match key { 'y' | 'Y' => \"yes\", ... };",
    );
    assert!(
        code().contains("matchkey{") && (code().contains("'n'|'N'") || code().contains("'N'|'n'")),
        "\nMatch on key, and give n and N one arm together, with a bar:  'n' | 'N'\n"
    );
}

#[test]
fn challenge_rock_paper_scissors() {
    expect_lines(
        &["you"],
        "You win with (1, 3), (2, 1) and (3, 2). The same number twice is a draw. I win the rest.",
    );
}

#[test]
fn challenge_matches_a_tuple() {
    assert!(
        code().contains("match(you,me){"),
        "\nLook at both at once:  let result = match (you, me) {{ ... }};\n"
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
