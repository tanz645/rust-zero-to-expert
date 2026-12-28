//! Day 40 · Slices
//! Borrow only a part. Check your work with:  cargo test -p day040_slices

// Warm-up · cargo run: this doesn't compile. greet only takes a whole String,
// but we also have a part of a text, and a text in quotes. Which type takes all three?
fn greet(name: &String) {
    println!("hi, {name}!");
}

fn warm_up() {
    let name = String::from("Ada Lovelace");
    greet(&name);
    greet(&name[..3]);
    greet("Bob");
}

// 1 · A file name without its ending: photo.png is photo. Without a dot, give back the whole name.
// Use find, like first_word in the video.
fn without_ending(file: &str) -> &str {
    file
}

// 2 · The first half of the numbers, as a slice. How long is the list? And what's half of it?
fn first_half(numbers: &[i32]) -> &[i32] {
    numbers
}

// 3 · The biggest number in a slice, with a loop. It should work for negative numbers, too.
fn biggest(numbers: &[i32]) -> i32 {
    numbers[0]
}

// Challenge · The last word of a text. If there's no space, it's the whole text.
// There's a method called rfind. It works like find, but it starts at the end.
fn last_word(text: &str) -> &str {
    text
}

fn main() {
    warm_up();
    println!("file: {}", without_ending("photo.png"));
    println!("file: {}", without_ending("cat.jpg"));
    println!("file: {}", without_ending("notes"));
    let scores = [12, 45, 7, 88, 31, 60];
    println!("first half: {:?}", first_half(&scores));
    println!("first half: {:?}", first_half(&[1, 2, 3, 4]));
    println!("best of all: {}", biggest(&scores));
    println!("best of the first half: {}", biggest(first_half(&scores)));
    println!("warmest day: {}", biggest(&[-7, -3, -9]));
    let text = String::from("learn some Rust");
    println!("last word: {}", last_word(&text));
    println!("last word: {}", last_word("crab"));
}
