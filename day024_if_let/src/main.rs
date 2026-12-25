//! Day 24 · if let, let else and while let
//! Take the value out of a Some. Check your work with:  cargo test -p day024_if_let

fn main() {
    // Warm-up · cargo run: this doesn't compile, because checked_sub might give back None.
    //           Add an else to the let. Print  "not enough coins"  in it, and leave with  return;
    let coins: u32 = 10;
    let Some(rest) = coins.checked_sub(3);
    println!("{rest} coins left");

    // 1 · You have 50. Try to buy something for 20, for 40 and for 60.
    //     Use  if let  with  wallet.checked_sub(price)  and an else. Print  "price 20: 30 left",
    //     or  "price 60: too expensive"  when there isn't enough
    let wallet: u32 = 50;
    for price in (20..=60).step_by(20) {
        println!("price {price}: ? of {wallet}");
    }

    // 2 · A table has 4 seats. Which groups fit, and how many seats are free?
    //     Use  let … else  with  seats.checked_sub(group).  When a group doesn't fit,
    //     print nothing, and go on to the next group with  continue;
    //     Print  "group of 2, free seats: 2"
    let seats: u32 = 4;
    for group in 2..=6 {
        println!("group of {group}, free seats: ? of {seats}");
    }

    // Challenge · Start at 1, and multiply by 3 again and again. A u8 stops at 255, so how far do you get?
    //     n.checked_mul(3)  works like checked_add, from day 11: Some of the answer, or None when it
    //     doesn't fit. Use  while let,  count the steps, and print every new number:  "times 3: 9"
    //     Make n and steps mut. The last line should be  "243 after 5 steps"
    let n: u8 = 1;
    let steps = 0;
    println!("{n} after {steps} steps");
}
