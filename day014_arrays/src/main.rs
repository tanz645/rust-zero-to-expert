//! Day 14 · Arrays & slices
//! A row of values of one type. Check your work with:  cargo test -p day014_arrays

fn main() {
    // Steps walked each day, Monday to Sunday.
    let steps: [u32; 7] = [4200, 8100, 6500, 9900, 7300, 12000, 5600];

    // Warm-up · cargo run: this doesn't compile, because index 7 is out of bounds.
    //           Seven days have the indexes 0 to 6. Print Sunday, the last day.
    println!("sunday: {}", steps[7]);

    // 1 · Add up the week with iter and sum, and find the best day with iter and max.
    let week_total: u32 = 0;
    let best = steps[0];
    println!("total: {week_total}, best: {best:?}");

    // 2 · Monday to Friday are the weekdays, Saturday and Sunday the weekend.
    //     Take each part as a slice: an ampersand and a range. The & means: look, don't copy
    //     (references get their own lesson on Day 37).
    let weekdays = &steps[..];
    let weekend = &steps[..];
    println!("weekdays: {weekdays:?}");
    println!("weekend: {weekend:?}");

    // 3 · Print the week with the latest day first: copy it, then reverse the copy.
    let latest_first = steps;
    println!("latest first: {latest_first:?}");

    // Challenge · add up each slice from 2 on its own, with iter and sum, like the week in 1.
    let weekdays_total: u32 = 0;
    let weekend_total: u32 = 0;
    println!("week: {week_total}, weekdays: {weekdays_total}, weekend: {weekend_total}");
}
