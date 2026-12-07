//! Day 9 · Variables and mutability
//! A day at the arcade. Check your work with:  cargo test -p day009_variables

fn main() {
    let player = "Ferris";
    let coins = 10;
    let tickets = 0;
    let mut prize = "a sticker";

    // Warm-up · this doesn't compile. Read the help line and fix it.
    let score = 0;
    score += 250;
    println!("{player} scored {score}.");

    // 1 · Play two games. Each game costs 3 coins (use -=) and wins 15 tickets (use +=).
    //     A variable that changes needs mut.

    println!("Coins left: {coins}, tickets: {tickets}");

    // 2 · cargo run shows a warning: one variable doesn't need mut. Fix it.
    println!("{player} trades {tickets} tickets for {prize}.");

    // Challenge · the queue moves: the first in line goes to the back.
    //             Use a fourth variable called temp, so the last line prints
    //               queue: Ferris, Cargo, Rust
    let first = "Rust";
    let second = "Ferris";
    let third = "Cargo";

    println!("queue: {first}, {second}, {third}");
}
