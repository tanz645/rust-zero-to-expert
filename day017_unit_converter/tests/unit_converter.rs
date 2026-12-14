//! Checks for the Day 17 build. Run them from the repo folder:
//!
//!     cargo test -p day017_unit_converter
//!
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::process::Command;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

/// Every line the finished converter prints, in order.
const EXPECTED: [&str; 9] = [
    "======== UNIT CONVERTER =========",
    "Bike ride     25.0 km =   15.5 mi",
    "Backpack      12.0 kg =   26.5 lb",
    "Oven         180.0 °C =  356.0 °F",
    "Bowling ball  16.0 lb =    7.3 kg",
    "Fever        102.2 °F =   39.0 °C",
    "Marathon      42.2 km =   26.2 mi",
    "-------- US SPEED LIMITS --------",
    "[55.0, 65.0, 70.0] mph = [89, 105, 113] km/h",
];

/// Runs the program and returns its standard output.
fn run() -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_day017_unit_converter"))
        .output()
        .expect("could not run the program");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Checks that the program prints the expected line that starts with `start`.
fn expect_row(start: &str, hint: &str) {
    let want = EXPECTED
        .iter()
        .find(|line| line.starts_with(start))
        .expect("a row from the list above");
    let stdout = run();
    let got = stdout
        .lines()
        .find(|line| line.starts_with(start))
        .unwrap_or("(no such line)");
    assert_eq!(got, *want, "\nThe {start} line should be: {want}\n{hint}\n");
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
    expect_row(
        "Oven",
        "If it doesn't compile: c_to_f wants an f64, but 180 is a whole number.",
    );
    assert!(
        code().contains("(\"Oven\",180.0)"),
        "\nMake 180 a float in the tuple:  (\"Oven\", 180.0)\n"
    );
}

#[test]
fn pounds_to_kilograms() {
    expect_row(
        "Bowling ball",
        "16 pounds is about 7.3 kilograms: lb times KG_PER_POUND.",
    );
    let code = code();
    assert!(
        code.contains("lb*KG_PER_POUND") || code.contains("KG_PER_POUND*lb"),
        "\nUse the constant in lb_to_kg:  lb * KG_PER_POUND\n"
    );
}

#[test]
fn fahrenheit_to_celsius() {
    expect_row(
        "Fever",
        "102.2 °F is 39.0 °C. Take away 32 first: (f - 32.0) * 5.0 / 9.0",
    );
    assert!(
        code().contains("f-32.0"),
        "\nIn f_to_c, take away 32 first:  (f - 32.0) * 5.0 / 9.0\n"
    );
}

#[test]
fn marathon_row() {
    expect_row(
        "Marathon",
        "Add a tuple row like the bike ride:  let (what, km) = (\"Marathon\", 42.195);",
    );
    assert!(
        code().contains("(\"Marathon\",42.195)"),
        "\nMake the row a tuple:  let (what, km) = (\"Marathon\", 42.195);\n"
    );
}

#[test]
fn challenge_speed_limits() {
    expect_row(
        "[55.0",
        "55 mph is 88.51 km/h: round it to 89 first, then cast it with as i32.",
    );
    let code = code();
    assert!(
        code.contains("fnmi_to_km("),
        "\nWrite the function above main:  fn mi_to_km(mi: f64) -> f64\n"
    );
    assert!(
        code.contains("mph[0]") && code.contains("mph[1]") && code.contains("mph[2]"),
        "\nConvert each limit from the array:  mi_to_km(mph[0]), and the same for 1 and 2\n"
    );
    assert!(
        code.contains(".round()asi32"),
        "\nRound before you cast:  mi_to_km(mph[0]).round() as i32\n"
    );
}

#[test]
fn prints_nine_lines() {
    let printed = run().lines().count();
    assert_eq!(
        printed,
        EXPECTED.len(),
        "\nThe program should print exactly {} lines, but it printed {printed}.\n",
        EXPECTED.len()
    );
}
