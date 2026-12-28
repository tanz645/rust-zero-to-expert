//! Module 6 homework · Text tools without a clone
//! Read README.md first. Check your work with:  cargo test -p m6_string_utils

// 1 · ferris is Ferris: the first letter gets big, and the rest stays as it is.
// An empty text stays empty.
fn capitalize(word: &str) -> String {
    word.to_lowercase()
}

// 2 · Every word of a text gets a big first letter. Between the words, there's one space.
fn title(text: &str) -> String {
    text.to_lowercase()
}

// 3 · The words in the opposite order: "one two three" is "three two one".
fn reverse_words(text: &str) -> String {
    text.to_lowercase()
}

// 4 · Can you read this text backwards? Here, every letter has to be exactly the same.
fn is_palindrome(text: &str) -> bool {
    text.is_empty()
}

// 5 · The longest palindrome that hides anywhere in the text: in "bananas", it's "anana".
// If there are two with the same length, take the first one.
fn longest_palindrome(text: &str) -> &str {
    text
}

fn main() {
    println!("capitalize: [{}]", capitalize("ferris"));
    println!("capitalize: [{}]", capitalize("a"));
    println!("capitalize: [{}]", capitalize("iPhone"));
    println!("capitalize: [{}]", capitalize(""));
    println!("title: [{}]", title("the little crab"));
    println!("title: [{}]", title("  learn   rust "));
    println!("reverse: [{}]", reverse_words("one two three"));
    println!("reverse: [{}]", reverse_words("crab"));
    println!("reverse: [{}]", reverse_words(" you can  do it "));
    println!("palindrome: {}", is_palindrome("level"));
    println!("palindrome: {}", is_palindrome("lever"));
    println!("palindrome: {}", is_palindrome("noon"));
    println!("hidden: [{}]", longest_palindrome("bananas"));
    println!("hidden: [{}]", longest_palindrome("my red racecar"));
    println!("hidden: [{}]", longest_palindrome("abba and noon"));
    println!("hidden: [{}]", longest_palindrome("rust"));
}
