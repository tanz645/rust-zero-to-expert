//! Checks for the Day 43 exercise. Run them from the repo folder:
//!
//!     cargo test -p day043_structs
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 16] = [
    "book: Dune, 412 pages",
    "happy birthday, Ada!",
    "birthday: Ada is 37",
    "a new player: Bob",
    "player: Bob, 0 points, 3 lives",
    "a new player: Cleo",
    "player: Cleo, 0 points, 3 lives",
    "sound: 70, 5, true",
    "room: from 1, 2",
    "room: to 6, 5",
    "inside 3, 4: true",
    "inside 1, 5: true",
    "inside 0, 3: false",
    "inside 7, 3: false",
    "inside 3, 1: false",
    "inside 3, 6: false",
];

/// Runs the program and returns its standard output. Stops it after 5 seconds,
/// so a loop with no way out can't keep the tests waiting forever.
fn run() -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_day043_structs"))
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
        &["book"],
        "Every field needs a value. Give the book its pages: 412,",
    );
}

#[test]
fn has_a_birthday() {
    expect_lines(
        &["birthday"],
        "Change the field with a dot: person.age += 1;",
    );
}

#[test]
fn makes_a_player() {
    expect_lines(
        &["player"],
        "The name comes from outside. Then points: 0, and lives: 3.",
    );
}

#[test]
fn mutes_the_sound() {
    expect_lines(
        &["sound"],
        "Make a new Sound with muted: true, and take the rest from normal.",
    );
    assert!(
        body("mute").contains("..normal"),
        "\nThe sound is right, but let the two dots do the work: Sound {{ muted: true, ..normal }}\n"
    );
}

#[test]
fn challenge_inside_the_room() {
    expect_lines(
        &[
            "inside 3, 4",
            "inside 1, 5",
            "inside 0, 3",
            "inside 7, 3",
            "inside 3, 1",
            "inside 3, 6",
        ],
        "Four questions: is x big enough, is x small enough, and the same for y. All four have to be true.",
    );
}

#[test]
fn the_room_stays_the_same() {
    expect_lines(
        &["room: from", "room: to"],
        "Don't change the room in main. It goes from 1, 2 to 6, 5.",
    );
}
