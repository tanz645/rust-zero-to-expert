//! Day 16 · const vs static vs let
//! Three ways to give a value a name. Check your work with:  cargo test -p day016_constants

// Warm-up · cargo run: this doesn't compile, because a const always needs its type.
//           Add it. The compiler suggests i32, but the credits below are u32, so use u32.
const PACK_PRICE = 5;
const START_CREDITS: u32 = 100;
const SECONDS_PER_DAY: u32 = 0;
const MB_PER_FILE: u64 = 250;

fn main() {
    println!("pack price: {PACK_PRICE}");

    // 1 · The version never changes while the app runs. Move it up, above fn main,
    //     as a static: a name in capitals, its type (u32), and its value.
    let version = 3;
    println!("version: {version}");

    // 2 · Fix SECONDS_PER_DAY at the top: let Rust work it out from hours, minutes and seconds,
    //     24 * 60 * 60, instead of typing the answer.
    println!("seconds per day: {SECONDS_PER_DAY}");

    // 3 · The player starts with START_CREDITS and buys 2 packs.
    //     Make credits a let mut box, then take off the price of 2 packs: 2 * PACK_PRICE.
    let credits = START_CREDITS;
    println!("credits left: {credits}");

    // Challenge · Log files. Add a const LOG_FILES, a usize of 4, at the top.
    //             Use it as the length of sizes: [0; LOG_FILES].
    //             The budget is LOG_FILES times MB_PER_FILE. LOG_FILES is a usize and
    //             MB_PER_FILE a u64: make them match with as u64.
    let sizes = [0; 1];
    let budget = MB_PER_FILE;
    println!("{} log files, budget: {budget} MB", sizes.len());
}
