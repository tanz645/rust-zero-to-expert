//! Module 3 homework · ATM simulator
//! Read README.md for the spec. Check your work with:  cargo test -p m3_atm

fn main() {
    let balance: u32 = 100;
    let mut lines = std::io::stdin().lines();

    println!("=== RUST BANK ===");
    println!("1 balance · 2 deposit · 3 withdraw · 4 quit");
    println!("(your balance is {balance}: delete this line when choice 1 works)");

    while let Some(Ok(choice)) = lines.next() {
        // 1 · Turn the choice into a number, and match it. See the README.
        println!("You chose {choice}");
    }
}
