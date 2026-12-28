// Number 3 · It should print:
//   the winner is Ada
// Who goes away too early, and at which line?
fn main() {
    let winner;
    {
        let name = String::from("Ada");
        winner = &name;
    }
    println!("the winner is {winner}");
}
