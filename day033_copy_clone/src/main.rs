//! Day 33 · Copy and clone
//! Which values are copied, and which ones move? Check your work with:  cargo test -p day033_copy_clone

// Warm-up · cargo run: this doesn't compile. The name should be on both sides of the badge.
fn badge() -> String {
    let name = String::from("Ferris");
    let front = name;
    let back = name;
    format!("{front} | {back}")
}

// 1 · Copied or moved? Write true when the type is copied, and false when it moves.
fn simple_types() -> [bool; 4] {
    [
        false, // i32
        false, // String
        false, // bool
        false, // char
    ]
}

fn group_types() -> [bool; 4] {
    [
        false, // (i32, bool)
        false, // (char, String)
        false, // [f64; 3]
        false, // [String; 2]
    ]
}

// 2 · This works, but there are three clones, and only one of them is needed. Remove the other two.
// Ask for every clone: is it a number? And do we use the old variable again after this line?
fn order() -> String {
    let drink = String::from("tea");
    let price = 3;
    let my_drink = drink.clone();
    let your_drink = drink.clone();
    let your_price = price.clone();
    format!("me: {my_drink} for {price}, you: {your_drink} for {your_price}")
}

// Challenge · An undo key. Every key adds its character to the text, but '<' takes the last step back.
// Before every normal key, save the text. For '<', go back to the saved text.
// Only one step is saved, so '<' two times in a row does the same as one time.
fn type_keys(keys: [char; 6]) -> String {
    let mut text = String::new();
    for key in keys {
        text.push(key);
    }
    text
}

fn main() {
    println!("badge: {}", badge());
    println!("simple types: {:?}", simple_types());
    println!("group types: {:?}", group_types());
    println!("order: {}", order());
    println!("typed: {}", type_keys(['h', 'e', 'y', '<', 'l', 'p']));
    println!("typed: {}", type_keys(['c', 'a', 't', 's', '<', '!']));
    println!("two undos: {}", type_keys(['a', 'b', 'c', '<', '<', 'd']));
}
