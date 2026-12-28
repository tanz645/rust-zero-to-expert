// Puzzle 9 · It should print:
//   day 1
//   day 2
//   for you: a book
// We give the gift away only once, on day 2. So why is Rust worried about day 3?
// No clone, please: tell Rust that there's no next round after that.
fn give(gift: String) {
    println!("for you: {gift}");
}

fn main() {
    let gift = String::from("a book");
    for day in 1..=3 {
        println!("day {day}");
        if day == 2 {
            give(gift);
        }
    }
}
