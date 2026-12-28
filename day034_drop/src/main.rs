//! Day 34 · Drop: who cleans up, and when?
//! Guests come and go, and lights turn off. Check your work with:  cargo test -p day034_drop

struct Guest(String);

// This is what happens when a guest leaves. You don't have to change it.
impl Drop for Guest {
    fn drop(&mut self) {
        println!("bye, {}", self.0);
    }
}

// Warm-up · cargo run: this doesn't compile. Say hello first, and let Ada leave after that.
fn warm_up() {
    let ada = Guest(String::from("Ada"));
    drop(ada);
    println!("hello, {}", ada.0);
}

// 1 · Four guests: A, B, C and D. In which order do they leave? Read the lines, and write down the order.
//
//     let a = Guest(String::from("A"));
//     {
//         let b = Guest(String::from("B"));
//         let c = Guest(String::from("C"));
//     }
//     let d = Guest(String::from("D"));
//     drop(a);
fn who_leaves_when() -> [char; 4] {
    ['?', '?', '?', '?']
}

// 2 · Bob should leave before the table is free. Don't use drop() here: use a block.
fn lunch() {
    let bob = Guest(String::from("Bob"));
    println!("lunch: {} eats soup", bob.0);
    println!("lunch: the table is free");
}

// 3 · Last in, first out: Gina leaves first. But at this party, they leave in the order they came:
// first Eva, then Finn, then Gina.
fn party() {
    let eva = Guest(String::from("Eva"));
    let finn = Guest(String::from("Finn"));
    let gina = Guest(String::from("Gina"));
    println!("party: {}, {} and {}", eva.0, finn.0, gina.0);
}

struct Light(String);

// Challenge, part 1 · Write impl Drop for Light, here. When a light goes away, it prints
// "light off: kitchen", with its own name.

// Challenge, part 2 · The kitchen light stays on the whole evening.
// But the bath light has to be off before the bedroom light goes on.
fn evening() {
    let kitchen = Light(String::from("kitchen"));
    println!("light on: {}", kitchen.0);
    let bath = Light(String::from("bath"));
    println!("light on: {}", bath.0);
    let bedroom = Light(String::from("bedroom"));
    println!("light on: {}", bedroom.0);
}

fn main() {
    warm_up();
    println!("order: {:?}", who_leaves_when());
    lunch();
    party();
    evening();
}
