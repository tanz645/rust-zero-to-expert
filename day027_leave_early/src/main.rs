//! Day 27 · Leave early
//! Check what's wrong first, and leave. Check your work with:  cargo test -p day027_leave_early

// Warm-up · cargo run: this doesn't compile. The ! says that no_such_day never comes back, but it does.
//           Make it stop the program: use  panic!  instead of  println!
fn no_such_day(day: i32) -> ! {
    println!("There is no day {day}");
}

fn opening_hours(day: i32) -> i32 {
    match day {
        1..=5 => 9,
        6 => 4,
        7 => 0,
        _ => no_such_day(day),
    }
}

// 1 · An odd number can't be halved. When  n % 2  isn't 0, print  "7: can't be halved",
//     and leave early with  return;   (no else)
fn half(n: i32) {
    println!("{n}: half is {}", n / 2);
}

// 2 · Make this function flat: check what's wrong first, and leave early. Use no else at all.
//     The program still prints the same ticket prices.
// 3 · Then write a doc comment right above it, with three slashes: one sentence that says what it does.
fn ticket(age: i32, seats: i32) -> i32 {
    if seats > 0 {
        if age >= 6 { 12 } else { 0 }
    } else {
        -1
    }
}

// 4 · Is it a real time? Hours go from 0 to 23, and minutes from 0 to 59.
//     Leave early with  return false;
fn real_time(hours: i32, minutes: i32) -> bool {
    hours < 24 && minutes < 60
}

// Challenge · What's the smallest number, from 2 on, that divides n? For 15 it's 3.
//     Try them with a for loop over  2..n  and return the number as soon as  n % number  is 0.
//     If nothing divides n, like for 13, give back n
fn smallest_divisor(n: i32) -> i32 {
    n
}

fn main() {
    println!("Monday: open {} hours", opening_hours(1));
    println!("Saturday: open {} hours", opening_hours(6));

    half(8);
    half(7);

    println!("age 30, 5 seats: {}", ticket(30, 5));
    println!("age 3, 5 seats: {}", ticket(3, 5));
    println!("age 30, 0 seats: {}", ticket(30, 0));

    println!("time 23:59? {}", real_time(23, 59));
    println!("time 24:00? {}", real_time(24, 0));
    println!("time 12:60? {}", real_time(12, 60));
    println!("time -1:30? {}", real_time(-1, 30));

    for n in 13..=17 {
        println!("{n} is divided by {}", smallest_divisor(n));
    }
    println!("49 is divided by {}", smallest_divisor(49));
}
