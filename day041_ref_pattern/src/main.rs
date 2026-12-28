//! Day 41 · ref, ref mut, and & in a pattern
//! Look into the box. Check your work with:  cargo test -p day041_ref_pattern

// Warm-up · cargo run: this doesn't compile. We only want to read the letter,
// but the match takes it out of the box. One small word fixes it.
fn warm_up() {
    let letter = Some(String::from("see you at 8"));
    match letter {
        Some(text) => println!("letter: {text}"),
        None => println!("no letter today"),
    }
    println!("still there: {letter:?}");
}

// 1 · How many numbers are bigger than 50? This works, but there's a star in it.
// Put an & into the pattern of the loop, so n is a normal number. Then you don't need the star.
fn count_big(numbers: &[i32]) -> i32 {
    let mut count = 0;
    for n in numbers {
        if *n > 50 {
            count += 1;
        }
    }
    count
}

// 2 · Make the word louder: put a '!' at the end of the text in the box.
fn louder() {
    let word = Some(String::from("hey"));
    match word {
        Some(_) => println!("what do we do here?"),
        None => println!("nothing to say"),
    }
    println!("louder: {word:?}");
}

// 3 · It's Bob's birthday. Take the name and the age out with one let: you only read the name,
// but you add 1 to the age. Then print: happy birthday, Bob! You're 30 now.
fn birthday() {
    let person = (String::from("Bob"), 29);
    println!("person: {person:?}");
}

// Challenge · Everybody with fewer than 10 points gets 10 points. Use one loop over the team,
// with a pattern for the name and the points, and print each player: Ada has 12
fn help_the_team() {
    let team = [
        (String::from("Ada"), 12),
        (String::from("Bob"), 4),
        (String::from("Cleo"), 9),
    ];
    println!("team: {team:?}");
}

fn main() {
    warm_up();
    println!("big numbers: {}", count_big(&[72, 12, 95, 50, 51]));
    louder();
    birthday();
    help_the_team();
}
