//! Module 4 homework · Number converter
//! Read README.md for the spec. Check your work with:  cargo test -p m4_converter

fn read_line() -> String {
    match std::io::stdin().lines().next() {
        Some(Ok(text)) => text,
        _ => panic!("nothing to read"),
    }
}

// 2 · Is every digit a 0 or a 1? This is only right for numbers with one digit.
fn is_binary(number: u64) -> bool {
    number < 2
}

// 3 · What's this binary number in decimal? 101 is 5. This is only right for 0 and 1.
fn to_decimal(binary: u64) -> u64 {
    binary
}

fn main() {
    println!("=== NUMBER CONVERTER ===");
    println!("1 from decimal · 2 from binary · 3 quit");
    let choice = read_line();
    // 1 · Turn the choice into a number, and match it, in a loop. See the README.
    println!("You chose {choice}");
    println!("Is 101 binary? {}", is_binary(101));
    println!("In decimal, it's {}", to_decimal(101));
}
