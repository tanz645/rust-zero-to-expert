// Puzzle 6 · Warm-up. It should print:
//   I wrote: hello
//   sent: hello
// No clone, please: one line is just in the wrong place.
fn main() {
    let message = String::from("hello");
    let sent = message;
    println!("I wrote: {message}");
    println!("sent: {sent}");
}
