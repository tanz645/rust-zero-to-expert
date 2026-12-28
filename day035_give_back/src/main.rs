//! Day 35 · Ownership and functions
//! Give a String away, and get it back. Check your work with:  cargo test -p day035_give_back

// Warm-up · cargo run: this doesn't compile. greet keeps the name, but main still needs it.
// Let greet give the name back, and catch it in warm_up.
fn greet(name: String) {
    println!("hello, {name}");
}

fn warm_up() {
    let name = String::from("Ada");
    greet(name);
    println!("bye, {name}");
}

// 1 · Make a text loud: put two exclamation marks at the end, with push, and give it back.
fn shout(text: String) -> String {
    text
}

// 2 · How many bytes long is the text? Give back both: the text and its length.
fn measure(text: String) -> (String, usize) {
    (text, 0)
}

// 3 · Two texts go in, and the longer one comes back. If they have the same length, it's the first one.
fn longer(a: String, b: String) -> String {
    if a.len() == b.len() { a } else { b }
}

struct Parcel {
    to: String,
    inside: String,
}

// 4 · Take out only what's inside. After that, print "unpack: that was for Ada", with parcel.to.
// Then give back what was inside. No clone, please!
fn unpack(parcel: Parcel) -> String {
    format!("{} for {}", parcel.inside, parcel.to)
}

// This one is finished: it adds a space and a letter to a card.
fn sign(mut card: String, letter: char) -> String {
    card.push(' ');
    card.push(letter);
    card
}

// Challenge · The card goes around, and everybody signs it, one after the other. Use a loop and sign.
// In every round, the card goes away. So how do you have it back for the next round?
fn pass_around(card: String, letters: [char; 4]) -> String {
    sign(card, letters[0])
}

fn main() {
    warm_up();
    println!("shout: {}", shout(String::from("hey")));
    let (text, n) = measure(String::from("strawberry"));
    println!("measure: {text} {n}");
    let first = longer(String::from("banana"), String::from("kiwi"));
    let second = longer(String::from("fig"), String::from("apple"));
    let third = longer(String::from("plum"), String::from("pear"));
    println!("longer: {first}");
    println!("longer: {second}");
    println!("longer: {third}");
    let parcel = Parcel {
        to: String::from("Ada"),
        inside: String::from("a red scarf"),
    };
    println!("unpack: {}", unpack(parcel));
    let card = String::from("Get well soon!");
    println!("card: {}", pass_around(card, ['A', 'B', 'C', 'D']));
}
