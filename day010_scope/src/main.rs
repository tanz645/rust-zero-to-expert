//! Day 10 · Scope and shadowing
//! Predict, then run. Check your work with:  cargo test -p day010_scope

fn main() {
    // Warm-up · this doesn't compile: a variable is used outside its block.
    //           Fix it, so the second line prints  score: 15
    let score = 10;
    {
        let bonus = 5;
        println!("bonus: {bonus}");
    }
    println!("score: {}", score + bonus);

    // Practice · shadow word with its length, so this prints  letters: 6
    let word = "shadow";
    println!("letters: {word}");

    // Puzzles · don't change them, and don't run them yet!
    //           Predict what each line prints, and write it in predictions.txt.

    // Puzzle 1
    let a = 5;
    let a = a + 1;
    let a = a * 2;
    println!("puzzle 1: {a}");

    // Puzzles 2 and 3
    let b = 3;
    {
        let b = b * 10;
        println!("puzzle 2: {b}");
    }
    println!("puzzle 3: {b}");

    // Puzzle 4
    let c = "four";
    let c = c.len();
    println!("puzzle 4: {c}");

    // Puzzle 5
    let mut d = 1;
    {
        d += 10;
    }
    println!("puzzle 5: {d}");

    // Puzzle 6
    let mut g = 1;
    let h = 5;
    {
        let h = h * 2;
        g += h;
    }
    g += h;
    println!("puzzle 6: {g}");
}
