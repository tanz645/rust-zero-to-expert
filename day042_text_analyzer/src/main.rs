//! Day 42 · A text analyzer
//! Small functions that read a text. Check your work with:  cargo test -p day042_text_analyzer

// Warm-up · cargo run: this doesn't compile. to_uppercase makes a new text, with big letters.
// But the arrow says that we give back a window. Change the arrow.
fn shout(word: &str) -> &str {
    word.to_uppercase()
}

// The same helper as in the video: no marks at the beginning and at the end.
fn clean(word: &str) -> &str {
    word.trim_matches(['.', ',', '!', '?'])
}

// 1 · The shortest word of a text, without its marks. If two words are equally short, take the first.
// Tip: start with the whole text. No word is longer than that.
fn shortest_word(text: &str) -> &str {
    clean(text)
}

// 2 · How many words have more letters than `letters`? The marks don't count.
fn count_longer(text: &str, letters: usize) -> i32 {
    println!("nobody has counted yet: {text}, {letters}");
    0
}

// 3 · Turn a word around: crab is barc.
fn turn_around(word: &str) -> String {
    word.to_lowercase()
}

// Challenge · Can you read the whole sentence backwards? Spaces, marks and big letters don't count.
// Tip: every letter has a method called is_alphabetic. It's true for a, and false for a space or a dot.
fn reads_backwards(text: &str) -> bool {
    text.is_empty()
}

fn main() {
    println!("shout: {}", shout("hello"));
    println!("shortest: {}", shortest_word("Ferris likes big, red hats."));
    println!("shortest: {}", shortest_word("Go! Learn Rust."));
    println!("longer than 3: {}", count_longer("The crab is red.", 3));
    println!("longer than 4: {}", count_longer("Seven big crabs.", 4));
    println!("backwards: {}", turn_around("crab"));
    println!("backwards: {}", turn_around("stressed"));
    println!("sentence 1: {}", reads_backwards("Never odd or even."));
    println!("sentence 2: {}", reads_backwards("Rust is fun!"));
    println!("sentence 3: {}", reads_backwards("No lemon, no melon."));
}
