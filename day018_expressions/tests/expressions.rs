//! Checks for the Day 18 exercise. Run them from the repo folder:
//!
//!     cargo test -p day018_expressions
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished program prints, in order.
const EXPECTED: [&str; 6] = [
    "area: 28",
    "perimeter: 22",
    "5 minutes = 300 seconds",
    "total: 41",
    "average: 7.5",
    "3725 seconds = 1 h 2 min 5 s",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day018_expressions"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks that line `n` (counting from 1) is exactly what it should be.
fn expect_line(n: usize, hint: &str) {
    let want = EXPECTED[n - 1];
    let stdout = run();
    let got = stdout.lines().nth(n - 1).unwrap_or("(nothing)");
    assert_eq!(got, want, "\nLine {n} should be: {want}\n{hint}\n");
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

/// What's between the curly braces of the first block after `start` (written without spaces).
fn block_after(start: &str) -> Option<String> {
    let code = code();
    let rest = &code[code.find(start)? + start.len()..];
    let open = rest.find('{')?;
    let mut depth = 0;
    for (i, c) in rest.char_indices().skip_while(|(i, _)| *i < open) {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(rest[open + 1..i].to_string());
        }
    }
    None
}

/// Checks that there's a function `name`, that it ends with its value, and that main uses it.
fn expect_function(name: &str, call: &str) -> String {
    let body = block_after(&format!("fn{name}("))
        .unwrap_or_else(|| panic!("\nWrite a function called {name}, above main.\n"));
    assert!(
        !body.contains("return"),
        "\nNo return needed in {name}: its last line, with no semicolon, is the value.\n"
    );
    let main = block_after("fnmain(").unwrap_or_default();
    assert!(
        main.contains(&call.replace(' ', "")),
        "\nLet the function work it out. In main, use  {call}\n"
    );
    body
}

#[test]
fn warm_up() {
    expect_line(
        1,
        "If it doesn't compile: remove the semicolon after  width * height  in area.",
    );
    expect_function("area", "area(7, 4)");
}

#[test]
fn perimeter_function() {
    expect_line(2, "2 times (width + height). Mind the parentheses.");
    expect_function("perimeter", "perimeter(7, 4)");
}

#[test]
fn to_seconds_function() {
    expect_line(3, "A minute has 60 seconds:  minutes * 60");
    expect_function("to_seconds", "to_seconds(5)");
}

#[test]
fn total_is_a_block() {
    expect_line(
        4,
        "12 times 3, plus 5. The block's last line has no semicolon.",
    );
    let block = block_after("fnmain(")
        .filter(|main| main.contains("lettotal={"))
        .and_then(|_| block_after("lettotal="))
        .expect("\nPut a block after the equals sign:  let total = { ... };\n");
    for line in ["letprice=12;", "letcount=3;", "letshipping=5;"] {
        assert!(
            block.contains(line),
            "\nMove all three lets (price, count and shipping) inside the block.\n"
        );
    }
}

#[test]
fn challenge_average() {
    expect_line(5, "Add up the three numbers, then divide by 3.0.");
    let body = expect_function("average", "average(6.0, 7.5, 9.0)");
    assert!(
        body.contains("let"),
        "\nInside average, keep the sum in a let first. Then the last line is the value.\n"
    );
}

#[test]
fn challenge_split_seconds() {
    expect_line(
        6,
        "Hours: seconds / 3600. Minutes: seconds % 3600 / 60. Seconds: seconds % 60.",
    );
    expect_function("split_seconds", "split_seconds(3725)");
}
