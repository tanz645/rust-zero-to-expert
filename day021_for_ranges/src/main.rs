//! Day 21 · while, for & ranges
//! Loops that count. Check your work with:  cargo test -p day021_for_ranges
//! If a program never stops, press Ctrl+C.

fn main() {
    // Warm-up · cargo run: this doesn't compile, because the loop changes fuel.
    //           Let fuel change, so it prints  3...  2...  1...  Liftoff!  (one per line)
    let fuel = 3;
    while fuel > 0 {
        println!("{fuel}...");
        fuel -= 1;
    }
    println!("Liftoff!");

    // 1 · Add up every number from 1 to 100 (100 included) with a for loop and a range.
    let total = 0;
    println!("sum of 1 to 100: {total}");

    // 2 · This counts the laps up: 1, 2, 3. Count them down instead, 3, 2, 1, with  .rev()
    for lap in 1..=3 {
        println!("lap {lap}");
    }

    // 3 · Fill a loading bar from 0% to 100%, in jumps of 25: 0%, 25%, 50%, 75%, 100%.
    //     Use a for loop with  .step_by(25)
    println!("loading: 0%");

    // Challenge · On day 1 you have 1 coin. Every day, your coins double.
    //     On which day do you have 1000 coins or more, for the first time?
    //     You don't know how many rounds it takes, so use  while
    let day = 1;
    let coins = 1;
    println!("day {day}: {coins} coins");
}
