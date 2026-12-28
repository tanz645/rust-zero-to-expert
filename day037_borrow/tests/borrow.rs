//! Checks for the Day 37 exercise. Run them from the repo folder:
//!
//!     cargo test -p day037_borrow
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 8] = [
    "playing: Hello Rust",
    "playing: Hello Rust",
    "minutes: Long Road 4",
    "same artist: false",
    "same artist: true",
    "total: 760 seconds",
    "longest: Big Sky",
    "still here: Long Road",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day037_borrow"))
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

#[test]
fn warm_up() {
    expect_lines(
        &["playing"],
        "play should only borrow: write &Song in its first line, and play(&song) in both calls.",
    );
    assert!(
        body("play").starts_with("song:&Song)"),
        "\nIt works, but let play borrow the song: fn play(song: &Song)\n"
    );
}

#[test]
fn rewrites_minutes() {
    expect_lines(
        &["minutes"],
        "250 seconds are 4 whole minutes. In main, it's now: let m = minutes(&song);",
    );
    assert!(
        body("minutes").starts_with("song:&Song)->i32"),
        "\nThe output is right, but minutes should only borrow: fn minutes(song: &Song) -> i32\n"
    );
}

#[test]
fn compares_two_songs() {
    expect_lines(
        &["same artist"],
        "Compare a.artist and b.artist, not the titles.",
    );
}

#[test]
fn adds_up_the_list() {
    expect_lines(
        &["total", "still here"],
        "Start with 0, and add song.seconds in every round.",
    );
}

#[test]
fn challenge_longest() {
    expect_lines(
        &["longest"],
        "Remember the best song so far, and start with the first one. At the end, you need a copy of its title.",
    );
}

#[test]
fn challenge_works_for_every_list() {
    let code = body("longest");
    assert!(
        code.contains("for") || code.contains("while") || code.contains("loop"),
        "\nUse a loop to find the longest song, so it works for every list.\n"
    );
}
