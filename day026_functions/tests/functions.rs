//! Checks for the Day 26 exercise. Run them from the repo folder:
//!
//!     cargo test -p day026_functions
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 16] = [
    "4 cups: 12",
    "is 1 even? false",
    "is 2 even? true",
    "is 3 even? false",
    "is 4 even? true",
    "0 C = 32 F",
    "20 C = 68 F",
    "100 C = 212 F",
    "3, 9, 5: 9",
    "8, 2, 4: 8",
    "1, 6, 7: 7",
    "-5 days late: 0",
    "0 days late: 0",
    "5 days late: 10",
    "10 days late: 20",
    "15 days late: 20",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day026_functions"))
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

/// Checks the lines with one of `marks` in them, in order.
/// Other tasks can be unfinished: each test looks only at its own lines.
fn expect_lines(marks: &[&str], hint: &str) {
    let ours = |line: &&str| marks.iter().any(|mark| line.contains(mark));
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

/// The body of one function, without comments, spaces or line breaks: from its line `fn name(`
/// to the next line that starts with `fn`, or nothing if it isn't there.
fn body(name: &str) -> String {
    let start = format!("fn {name}(");
    let mut lines = SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or("").trim())
        .skip_while(|line| !line.starts_with(&start));
    let first = lines.next().unwrap_or("");
    let rest: String = lines.take_while(|line| !line.starts_with("fn ")).collect();
    let body = format!("{first}{rest}")
        .split_whitespace()
        .collect::<String>();
    body.split_once('(')
        .map_or(String::new(), |(_, body)| body.to_string())
}

/// Checks that the function is there, says what comes back, and is called in main.
fn expect_function(name: &str, gives: &str) {
    let body = body(name);
    assert!(
        !body.is_empty(),
        "\nWrite a function called {name}, above main:  fn {name}(...) -> {gives} {{ ... }}\n"
    );
    assert!(
        body.contains(&format!(")->{gives}{{")),
        "\nThe first line of {name} should say what comes back:  -> {gives}\n"
    );
    let code = code();
    let main = code.split_once("fnmain(").map_or("", |(_, rest)| rest);
    assert!(
        main.contains(&format!("{name}(")),
        "\nCall {name} in main, and print what it gives back.\n"
    );
}

#[test]
fn warm_up() {
    expect_function("coffee", "i32");
    expect_lines(
        &["cups"],
        "The math is right already. Fix only the first line.",
    );
}

#[test]
fn even_numbers() {
    expect_function("is_even", "bool");
    expect_lines(&["even?"], "The last line is the answer:  n % 2 == 0");
}

#[test]
fn celsius_to_fahrenheit() {
    expect_function("c_to_f", "f64");
    expect_lines(
        &[" C = "],
        "The last line is the answer:  celsius * 9.0 / 5.0 + 32.0",
    );
}

#[test]
fn biggest_of_three() {
    expect_function("max3", "i32");
    expect_lines(
        &["3, 9, 5", "8, 2, 4", "1, 6, 7"],
        "First: is a bigger than both others? If not, only b and c are left.",
    );
}

#[test]
fn challenge_fine() {
    expect_function("fine", "i32");
    expect_lines(
        &["days late"],
        "0 when it's on time, then 2 for every day, and never more than 20.",
    );
}

#[test]
fn challenge_leaves_early() {
    assert!(
        body("fine").contains("return0;"),
        "\nWhen the book is on time, leave the function early:  return 0;\n"
    );
}
