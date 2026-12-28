// Number 3 · It should print:
//   the cup is 100 percent full
// refill wants to change the cup, but it may only look. You need mut in three places.
struct Cup(i32);

fn refill(cup: &Cup) {
    cup.0 = 100;
}

fn main() {
    let cup = Cup(20);
    refill(&cup);
    println!("the cup is {} percent full", cup.0);
}
