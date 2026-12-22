//! Day 19 · if & else
//! if hands back a value. Check your work with:  cargo test -p day019_if_else

/// The grade for a score: A from 90, B from 80, C from 70, and F for the rest.
fn grade(score: i32) -> char {
    // 1 · Add the two missing roads with else if: 'B' and 'C'.
    if score >= 90 { 'A' } else { 'F' }
}

/// How many days a year has: 366 in a leap year, 365 in the others.
fn days_in_year(year: i32) -> i32 {
    // Challenge · A year divisible by 4 is a leap year, but not if it's divisible by 100,
    //     unless it's also divisible by 400. This checks only the 4, so 1900 is wrong.
    //     The first true road wins: which check has to come first?
    if year % 4 == 0 { 366 } else { 365 }
}

fn main() {
    // Warm-up · cargo run: this doesn't compile, because the two roads hand back different types.
    //           Make the second road the text  leave the umbrella
    let rain = true;
    let advice = if rain { "take an umbrella" } else { 0 };
    println!("rain: {rain}, {advice}");

    // The grades use your function from 1. They should print  95: A, 85: B, 74: C, 40: F
    println!(
        "95: {}, 85: {}, 74: {}, 40: {}",
        grade(95),
        grade(85),
        grade(74),
        grade(40)
    );

    // 2 · Tickets: 5 if you're under 12, 7 if you're 65 or older, 12 for everyone else.
    //     Work out the price with  let price = if age ...  so it prints  age 10: ticket 5
    let age = 10;
    let price = 12;
    println!("age {age}: ticket {price}");

    // 3 · Put an if right inside println!, so it prints  7 is odd
    //     A number is even when  number % 2 == 0
    let number = 7;
    println!("{number} is ?");

    // The years use days_in_year. They should print  1900: 365, 2000: 366, 2023: 365, 2024: 366
    println!(
        "1900: {}, 2000: {}, 2023: {}, 2024: {}",
        days_in_year(1900),
        days_in_year(2000),
        days_in_year(2023),
        days_in_year(2024)
    );
}
