//! Day 31 · Stack and heap
//! Get a pencil and paper, and open WORKSHEET.md. Check your work with:  cargo test -p day031_stack_heap

// Warm-up · cargo run: this doesn't compile. The text wants to grow.
fn excited() -> String {
    let text = String::from("Hi");
    text.push('!');
    text
}

// 1 · WORKSHEET.md has four snippets. For each one: (bytes on the stack, bytes on the heap).
fn snippet_a() -> (usize, usize) {
    (0, 0)
}

fn snippet_b() -> (usize, usize) {
    (0, 0)
}

fn snippet_c() -> (usize, usize) {
    (0, 0)
}

fn snippet_d() -> (usize, usize) {
    (0, 0)
}

// 2 · Build a String with n stars. Start with an empty one: String::new(). stars(5) is *****
fn stars(n: usize) -> String {
    format!("{n} stars, please")
}

// Challenge · Push n stars, one by one. How many times does the String get a bigger shelf?
// Watch capacity(): when it's a new number, that's a new shelf.
fn new_shelves(n: usize) -> usize {
    n
}

fn main() {
    println!("excited: {}", excited());
    println!("snippet A: {:?}", snippet_a());
    println!("snippet B: {:?}", snippet_b());
    println!("snippet C: {:?}", snippet_c());
    println!("snippet D: {:?}", snippet_d());
    println!("1 star: {}", stars(1));
    println!("5 stars: {}", stars(5));
    println!("shelves for 8 letters: {}", new_shelves(8));
    println!("shelves for 9 letters: {}", new_shelves(9));
    println!("shelves for 100 letters: {}", new_shelves(100));
    println!("shelves for 1000 letters: {}", new_shelves(1000));
}
