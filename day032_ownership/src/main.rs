//! Day 32 · Ownership
//! Read PUZZLES.md first: you're the compiler! Check your work with:  cargo test -p day032_ownership

// Warm-up · cargo run: this doesn't compile. Who has the key when we say hello?
fn greeting() -> String {
    let name = String::from("Ferris");
    let guest = name;
    format!("Hello, {name}!")
}

// 1 · PUZZLES.md has six small programs. Does it compile? Write true or false for each one.
fn puzzles_a_to_c() -> [bool; 3] {
    [false, false, false]
}

fn puzzles_d_to_f() -> [bool; 3] {
    [false, false, false]
}

// 2 · Swap the two cups: after that, the coffee is on the left, and the tea is on the right.
// Move the texts, don't write new ones. A third variable helps, like an empty table.
fn swapped() -> String {
    let left = String::from("tea");
    let right = String::from("coffee");
    format!("{left} | {right}")
}

// 3 · Find the longest word. When a word is longer than the best one, move it into best.
fn longest() -> String {
    let words = [
        String::from("cup"),
        String::from("teapot"),
        String::from("spoon"),
        String::from("kettle"),
    ];
    let mut best = String::new();
    for word in words {
        best = word;
    }
    best
}

// Challenge · The shell game. In every round, each cup moves one place to the right,
// and the last one goes to the front. After 1 round: shell | pearl | stone
fn shell_game(rounds: i32) -> String {
    let left = String::from("pearl");
    let middle = String::from("stone");
    let right = String::from("shell");
    format!("{rounds} rounds: {left} | {middle} | {right}")
}

fn main() {
    println!("greeting: {}", greeting());
    println!("puzzles A to C: {:?}", puzzles_a_to_c());
    println!("puzzles D to F: {:?}", puzzles_d_to_f());
    println!("swapped: {}", swapped());
    println!("longest: {}", longest());
    println!("game, 0 rounds: {}", shell_game(0));
    println!("game, 1 round: {}", shell_game(1));
    println!("game, 2 rounds: {}", shell_game(2));
    println!("game, 100 rounds: {}", shell_game(100));
}
