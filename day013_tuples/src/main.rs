//! Day 13 · Tuples
//! Several values in one. Check your work with:  cargo test -p day013_tuples

/// Hands back the smallest, the biggest and the average of three numbers.
fn stats(a: f64, b: f64, c: f64) -> (f64, f64, f64) {
    // 3 · Change this line. a.min(b) gives the smaller of two, a.max(b) the bigger.
    (a, b, c)
}

fn main() {
    // Warm-up · cargo run: this doesn't compile, because the tuple has no field 3.
    //           Count from 0: which number holds the humidity? Fix it, so it prints  humidity: 61 %
    let reading = (23.5, 61, true);
    println!("humidity: {} %", reading.3);

    // 1 · Take the reading apart with  let (temp, humidity, raining) = reading;
    //     and print all three, so it prints  23.5 °C, 61 %, raining: true
    println!("? °C, ? %, raining: ?");

    // 2 · Home scores 2, away scores 1. Change the parts with score.0 and score.1
    //     (to change a part, the tuple has to be mut).
    let score = (0, 0);
    println!("home {} : away {}", score.0, score.1);

    // 3 · Finish stats (at the top), so it prints  min 2, max 9, average 5
    let (low, high, average) = stats(4.0, 9.0, 2.0);
    println!("min {low}, max {high}, average {average}");

    // Challenge · flip the grid: its rows become its columns, so it prints  ((1, 3), (2, 4))
    let grid = ((1, 2), (3, 4));
    let flipped = grid;
    println!("{grid:?}");
    println!("{flipped:?}");
}
