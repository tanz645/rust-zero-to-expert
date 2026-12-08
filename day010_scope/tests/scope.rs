//! Checks for the Day 10 exercise. Run them from the repo folder:
//!
//!     cargo test -p day010_scope
//!
//! Don't change this file. Change `src/main.rs` and `predictions.txt` until every test passes.

use std::path::Path;
use std::process::Command;

/// The exercise file, read as text so the tests can see how you changed it.
const SOURCE: &str = include_str!("../src/main.rs");

/// The puzzles as they start, from Puzzle 1 to the end of main. They must not change.
const PUZZLES: &str = r#"
    let a = 5;
    let a = a + 1;
    let a = a * 2;
    println!("puzzle 1: {a}");
    let b = 3;
    {
        let b = b * 10;
        println!("puzzle 2: {b}");
    }
    println!("puzzle 3: {b}");
    let c = "four";
    let c = c.len();
    println!("puzzle 4: {c}");
    let mut d = 1;
    {
        d += 10;
    }
    println!("puzzle 5: {d}");
    let mut g = 1;
    let h = 5;
    {
        let h = h * 2;
        g += h;
    }
    g += h;
    println!("puzzle 6: {g}");
}
"#;

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day010_scope"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Line `n` (counting from 1) of what the program prints.
fn line(n: usize) -> String {
    run().lines().nth(n - 1).unwrap_or("(nothing)").to_string()
}

/// The source code with every comment taken out.
fn code() -> String {
    SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Text with all spaces and line breaks taken out, so formatting doesn't matter.
fn squash(text: &str) -> String {
    text.split_whitespace().collect()
}

/// Your predictions.txt, read fresh every time the tests run.
fn predictions() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("predictions.txt");
    std::fs::read_to_string(path).expect("could not read predictions.txt: is it still there?")
}

/// Checks your prediction for puzzle `n` against what the program really prints.
fn check_prediction(n: usize) {
    let label = format!("puzzle {n}:");
    let stdout = run();
    let real = stdout
        .lines()
        .find_map(|l| l.strip_prefix(&label))
        .unwrap_or("(missing)")
        .trim();
    let text = predictions();
    let guess = text
        .lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix(&label))
        .map(|g| g.trim().to_string());
    match guess {
        None => panic!("\npredictions.txt has no line for puzzle {n}. Put it back:  {label} ?\n"),
        Some(g) if g == "?" || g.is_empty() => panic!(
            "\nPuzzle {n}: replace the ? in predictions.txt with what you think it prints.\n"
        ),
        Some(g) => assert!(
            g == real,
            "\nPuzzle {n}: you predicted {g}, but that's not what it prints.\n\
             Run  cargo run -p day010_scope,  look at puzzle {n} and work out why. Then fix your prediction.\n"
        ),
    }
}

#[test]
fn warm_up_score() {
    assert_eq!(
        line(1),
        "bonus: 5",
        "\nLine 1 should be: bonus: 5\nIf it doesn't compile: bonus lives in its block. Read the help line.\n"
    );
    assert_eq!(
        line(2),
        "score: 15",
        "\nLine 2 should be: score: 15\nThe last line needs to see bonus. Move let bonus = 5; so it's in scope there.\n"
    );
    assert!(
        squash(&code()).contains("score+bonus"),
        "\nKeep  score + bonus  on the score line: make bonus visible there, don't type 15.\n"
    );
}

#[test]
fn word_becomes_its_length() {
    assert_eq!(
        line(3),
        "letters: 6",
        "\nLine 3 should be: letters: 6\nShadow word with its length:  let word = word.len();\n"
    );
    let code = squash(&code());
    assert!(
        code.contains(r#"letword="shadow";"#) && code.contains("letword=word.len();"),
        "\nKeep  let word = \"shadow\";  and shadow it on the next line:  let word = word.len();\n"
    );
}

#[test]
fn puzzles_unchanged() {
    let code = squash(&code());
    assert!(
        code.ends_with(&squash(PUZZLES)),
        "\nThe puzzles have changed. Put them back the way they were: predict, don't edit!\n\
         (You can add comments. The code itself must stay the same.)\n"
    );
    let stdout = run();
    let printed: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        printed.len(),
        9,
        "\nThe program should print exactly 9 lines: bonus, score, letters and the 6 puzzles. It printed {}.\n",
        printed.len()
    );
}

#[test]
fn predictions_1_to_3() {
    for n in 1..=3 {
        check_prediction(n);
    }
}

#[test]
fn predictions_4_to_6() {
    for n in 4..=6 {
        check_prediction(n);
    }
}

#[test]
fn challenge_explain_two() {
    let text = predictions();
    let after = text
        .split("# Challenge")
        .nth(1)
        .expect("\nKeep the line  # Challenge · ...  in predictions.txt, and write your explanations below it.\n");
    let explained = after
        .lines()
        .skip(1)
        .filter(|l| l.trim_start().starts_with('#'))
        .filter(|l| l.split_whitespace().count() >= 5)
        .count();
    assert!(
        explained >= 2,
        "\nChallenge: below the # Challenge line in predictions.txt, explain two tricky puzzles,\n\
         one comment line each, like:  # puzzle 3: ... because ...\n"
    );
}
