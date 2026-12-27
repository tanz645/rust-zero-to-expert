//! Day 26 · Functions
//! Put something in, get something back. Check your work with:  cargo test -p day026_functions

// Warm-up · cargo run: this doesn't compile. A coffee costs 3, and the last line gives back a number.
//           But the first line doesn't say what comes back. Fix the first line
fn coffee(cups: i32) {
    cups * 3
}

// Write your own functions here, between coffee and main.

fn main() {
    println!("4 cups: {}", coffee(4));

    // 1 · Write  fn is_even(n: i32) -> bool
    //     A number is even when n % 2 is 0. Call it here, so it prints  "is 1 even? false"
    for n in 1..=4 {
        println!("is {n} even? ?");
    }

    // 2 · Write  c_to_f.  It takes Celsius, an f64, and gives back Fahrenheit, an f64:
    //     times 9.0, divided by 5.0, plus 32.0. Call it in all three lines:  "20 C = 68 F"
    println!("0 C = ? F");
    println!("20 C = ? F");
    println!("100 C = ? F");

    // 3 · Write  max3.  It takes three i32 numbers, and gives back the biggest one.
    //     Use  if  and  else.  Call it in all three lines:  "3, 9, 5: 9"
    println!("3, 9, 5: ?");
    println!("8, 2, 4: ?");
    println!("1, 6, 7: ?");

    // Challenge · Write  fine.  It takes the days a library book is late, an i32, and gives back an i32.
    //     On time (0 days or less)? The fine is 0. Leave early with  return.
    //     Late? It costs 2 for every day, but never more than 20.
    //     Call it here, so it prints  "5 days late: 10"
    for days in (-5..=15).step_by(5) {
        println!("{days} days late: ?");
    }
}
