//! Day 28 · Think first
//! First the steps in words, then the Rust. Check your work with:  cargo test -p day028_think_first

// Warm-up · cargo run: this doesn't compile. One little word is missing. The error tells you where.
fn digit_sum(number: i32) -> i32 {
    let left = number;
    let mut sum = 0;
    while left > 0 {
        sum += left % 10;
        left /= 10;
    }
    sum
}

// 1 · How many digits does a number have? 472 has 3. The steps are ready. Turn each line into Rust:
//         start with a count of 0
//         as long as there are digits left:
//             add 1 to the count
//             take the last digit away
//         the answer is the count
fn count_digits(number: i32) -> i32 {
    number
}

// 2 · What's the biggest digit in a number? In 472 it's 7. Finish the steps first, then write the Rust:
//         start with a biggest digit of 0
//         as long as there are digits left:
//             is the last digit bigger than ...
//             ...
//         the answer is ...
fn biggest_digit(number: i32) -> i32 {
    number
}

// 3 · You want to buy something. In week 1 you save 10, in week 2 you save 20, in week 3 you save 30,
//     and so on. After how many weeks do you have enough? For a price of 60, it's 3 weeks.
//     Do it by hand first, for 60 and for 100. Then write your own steps here:
//
fn weeks_to_save(price: i32) -> i32 {
    price
}

// Challenge · A famous puzzle. Is the number even? Halve it. Is it odd? Times 3, plus 1.
//     Do that again and again, until you get to 1. How many steps does it take?
//     By hand, for 6:  6 -> 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1  is 8 steps. Write your own steps here:
//
fn steps_to_one(number: i32) -> i32 {
    number
}

fn main() {
    println!("digit sum of 472: {}", digit_sum(472));
    println!("digit sum of 90210: {}", digit_sum(90210));

    println!("7 has {} digits", count_digits(7));
    println!("472 has {} digits", count_digits(472));
    println!("90210 has {} digits", count_digits(90210));

    println!("biggest digit of 472: {}", biggest_digit(472));
    println!("biggest digit of 90210: {}", biggest_digit(90210));
    println!("biggest digit of 118: {}", biggest_digit(118));

    println!("price 60: {} weeks", weeks_to_save(60));
    println!("price 100: {} weeks", weeks_to_save(100));
    println!("price 101: {} weeks", weeks_to_save(101));

    println!("from 1 to 1: {} steps", steps_to_one(1));
    println!("from 6 to 1: {} steps", steps_to_one(6));
    println!("from 7 to 1: {} steps", steps_to_one(7));
    println!("from 27 to 1: {} steps", steps_to_one(27));
}
