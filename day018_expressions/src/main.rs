//! Day 18 · Expressions & statements
//! A block gives back its last expression. Check your work with:  cargo test -p day018_expressions

/// The area of a rectangle.
fn area(width: i32, height: i32) -> i32 {
    width * height;
}

fn main() {
    // Warm-up · cargo run: this doesn't compile, because one semicolon throws a value away.
    //           Find it (it isn't in main) and fix it, so it prints  area: 28
    println!("area: {}", area(7, 4));

    // 1 · Above main, write  fn perimeter(width: i32, height: i32) -> i32
    //     It gives back 2 times (width + height). Use it here, so it prints  perimeter: 22
    println!("perimeter: ?");

    // 2 · Above main, write  fn to_seconds(minutes: i32) -> i32
    //     Use it here, so it prints  5 minutes = 300 seconds
    println!("5 minutes = ? seconds");

    // 3 · Turn total into a block: move the three lets inside curly braces after  let total =
    //     and let the block's last line give back the value. It still prints  total: 41
    let price = 12;
    let count = 3;
    let shipping = 5;
    let total = price * count + shipping;
    println!("total: {total}");

    // Challenge · Above main, write  fn average(a: f64, b: f64, c: f64) -> f64
    //     Its body has a let for the sum, then the value. Call it with 6.0, 7.5 and 9.0,
    //     so it prints  average: 7.5
    println!("average: ?");

    // Challenge · Above main, write  fn split_seconds(seconds: i32) -> (i32, i32, i32)
    //     It gives back hours, minutes and seconds. An hour is 3600 seconds, and % gives what's left.
    //     Take the tuple apart here, so it prints  3725 seconds = 1 h 2 min 5 s
    println!("3725 seconds = ? h ? min ? s");
}
