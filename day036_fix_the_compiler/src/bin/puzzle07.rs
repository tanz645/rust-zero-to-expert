// Puzzle 7 · It should print:
//   the cook makes: soup
//   the bill for Ada: soup, 9
// The cook and the bill both need the dish. One small clone is fine, but clone as little as possible.
struct Order {
    guest: String,
    dish: String,
    price: i32,
}

fn print_bill(order: Order) {
    println!(
        "the bill for {}: {}, {}",
        order.guest, order.dish, order.price
    );
}

fn main() {
    let order = Order {
        guest: String::from("Ada"),
        dish: String::from("soup"),
        price: 9,
    };
    let cook = order.dish;
    println!("the cook makes: {cook}");
    print_bill(order);
}
