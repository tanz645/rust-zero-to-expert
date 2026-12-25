//! Checks for the Day 24 exercise. Run them from the repo folder:
//!
//!     cargo test -p day024_if_let
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 13] = [
    "7 coins left",
    "price 20: 30 left",
    "price 40: 10 left",
    "price 60: too expensive",
    "group of 2, free seats: 2",
    "group of 3, free seats: 1",
    "group of 4, free seats: 0",
    "times 3: 3",
    "times 3: 9",
    "times 3: 27",
    "times 3: 81",
    "times 3: 243",
    "243 after 5 steps",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day024_if_let"))
        .stdout(Stdio::piped())
        .spawn()
        .expect("could not run the program");
    let start = Instant::now();
    while child.try_wait().expect("could not check").is_none() {
        if start.elapsed() > Duration::from_secs(5) {
            child.kill().expect("could not stop the program");
            child.wait().expect("could not stop the program");
            panic!("\nThe program never stopped: one of your loops has no way out.\n");
        }
        sleep(Duration::from_millis(10));
    }
    let out = child.wait_with_output().expect("could not read the output");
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
    expect_lines(
        &["7 coins", "not enough"],
        "Add an else to the let:  else { println!(\"not enough coins\"); return; };",
    );
    assert!(
        between("letSome(rest)=coins.checked_sub(3)", "letwallet").contains("else{"),
        "\nKeep the let, and add an else that leaves:  let Some(rest) = ... else {{ ... }};\n"
    );
}

#[test]
fn prices() {
    expect_lines(
        &["price"],
        "Use  if let Some(left) = wallet.checked_sub(price) { ... } else { ... }",
    );
    assert!(
        between("forpricein", "letseats").contains("ifletSome("),
        "\nTake the value out with  if let Some(left) = wallet.checked_sub(price)\n"
    );
}

#[test]
fn groups() {
    expect_lines(
        &["group"],
        "Use  let Some(free) = seats.checked_sub(group) else { continue; };",
    );
    assert!(
        between("forgroupin", "letmutn").contains("else{continue;"),
        "\nWhen the group doesn't fit, leave this round:  else {{ continue; }};\n"
    );
}

#[test]
fn challenge_times_three() {
    expect_lines(
        &["times 3", "243 after", "1 after"],
        "In every round: save the new number in n, add 1 to steps, and print n.",
    );
}

#[test]
fn challenge_uses_while_let() {
    assert!(
        code().contains("whileletSome(") && code().contains(".checked_mul(3)"),
        "\nLoop with  while let Some(next) = n.checked_mul(3) {{ ... }}\n"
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
