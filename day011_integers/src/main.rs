//! Day 11 · Integers and overflow
//! Every number has a size. Check your work with:  cargo test -p day011_integers

fn main() {
    // Warm-up · cargo run: this doesn't compile, because the sum overflows a u8.
    //           Pick a type that fits, so it prints  volume: 260
    let volume: u8 = 250;
    let louder = volume + 10;
    println!("volume: {louder}");

    // 1 · Print the smallest and largest value of each type, with ::MIN and ::MAX.
    println!("i8: ? to ?");
    println!("u16: ? to ?");
    println!("i64: ? to ?");

    // 2 · A health bar can't go below 0. Take 30 damage with saturating_sub.
    let health: u8 = 10;
    let after_hit = health;
    println!("health: {health}, then {after_hit}");

    // 3 · The odometer rolls over to 0 after its MAX. Drive 10 more with wrapping_add.
    let odometer: u16 = 65_530;
    let after_drive = odometer;
    println!("odometer: {odometer}, then {after_drive}");

    // Challenge · a bank balance can't go below 0. Withdraw with checked_sub,
    //             and print what it gives back with {:?}: Some(...) or None.
    let balance: u32 = 100;
    println!("balance: {balance}");
    println!("withdraw 30: ?");
    println!("withdraw 150: ?");
}
