//! Module 5 homework · Ownership journal
//! Read JOURNAL.md first, and draw. Then write your answers here, and check them:
//!     cargo test -p m5_journal

// Who owns the text at the line HERE? Write the name of the variable, or "nobody".
fn owners_1_to_5() -> [String; 5] {
    [
        String::from("?"),
        String::from("?"),
        String::from("?"),
        String::from("?"),
        String::from("?"),
    ]
}

fn owners_6_to_10() -> [String; 5] {
    [
        String::from("?"),
        String::from("?"),
        String::from("?"),
        String::from("?"),
        String::from("?"),
    ]
}

// How many texts are on the heap at the line HERE?
fn texts_1_to_5() -> [i32; 5] {
    [-1, -1, -1, -1, -1]
}

fn texts_6_to_10() -> [i32; 5] {
    [-1, -1, -1, -1, -1]
}

fn main() {
    let mut snippet = 1;
    for owner in owners_1_to_5() {
        println!("snippet {snippet}, owner: {owner}");
        snippet += 1;
    }
    for owner in owners_6_to_10() {
        println!("snippet {snippet}, owner: {owner}");
        snippet += 1;
    }
    snippet = 1;
    for texts in texts_1_to_5() {
        println!("snippet {snippet}, texts: {texts}");
        snippet += 1;
    }
    for texts in texts_6_to_10() {
        println!("snippet {snippet}, texts: {texts}");
        snippet += 1;
    }
}
