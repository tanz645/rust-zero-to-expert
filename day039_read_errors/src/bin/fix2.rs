// Number 2 · It should print:
//   a photo of the chocolate cake
//   eating the chocolate cake
// The help line has an idea. But do you really need a second cake?
struct Cake(String);

fn eat(cake: Cake) {
    println!("eating the {} cake", cake.0);
}

fn main() {
    let cake = Cake(String::from("chocolate"));
    let photo = &cake;
    eat(cake);
    println!("a photo of the {} cake", photo.0);
}
