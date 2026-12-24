//! Day 23 · match guards and @
//! An if on an arm, and a name that keeps the value. Check your work with:  cargo test -p day023_match_guards

fn main() {
    // Warm-up · cargo run: this doesn't compile. Every arm has a guard, and Rust doesn't count those.
    //           Add a last arm without a guard. It should give back  "zero"
    let n = 0;
    let sign = match n {
        n if n > 0 => "above zero",
        n if n < 0 => "below zero",
    };
    println!("{n} is {sign}");

    // 1 · How full is the battery? 0 is "empty" and 100 is "full".
    //     Below 30 is "low": use a guard for that one. Everything else is "okay"
    for battery in (0..=100).step_by(25) {
        let state = "?";
        println!("battery {battery}: {state}");
    }

    // 2 · A quiz has two halves: 8 points and 7 points. Replace the println! below with a match on  8 + 7
    //     0 to 9 prints    "9 points: try again"      10 to 17 prints  "10 points: passed"
    //     18 to 20 prints  "18 points: great"         anything else    "not a score"
    //     Use an @ to check the range, and to keep the points:  s @ 10..=17
    println!("? points: ?");

    // Challenge · Triangles: a, b and c are the lengths of the three sides.
    //     When a + b is not more than c, the sides don't meet:  "not a triangle"
    //     All three the same: "all sides equal". Only two the same: "two sides equal".
    //     The rest: "no sides equal". Match on the tuple (a, b, c), and think about the order
    let a = 3;
    for b in 3..=4 {
        for c in 3..=7 {
            let kind = "?";
            println!("sides {a}, {b}, {c}: {kind}");
        }
    }
}
