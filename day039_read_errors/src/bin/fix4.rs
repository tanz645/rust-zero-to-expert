// Number 4 · It should print:
//   first: milk
//   second: eggs!
// We borrow the first box, and we change the second one. That's fine for us, but not for Rust:
// it doesn't look at the numbers in the brackets. For Rust, you've borrowed the whole list.
fn main() {
    let mut list = [String::from("milk"), String::from("eggs")];
    let first = &list[0];
    let second = &mut list[1];
    second.push('!');
    println!("first: {first}");
    println!("second: {second}");
}
