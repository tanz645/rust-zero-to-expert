// Number 2 · It should print:
//   3 points
// Two writers at the same time! Let them write one after the other.
struct Board(i32);

fn main() {
    let mut board = Board(0);
    let ada = &mut board;
    let bob = &mut board;
    ada.0 += 1;
    bob.0 += 2;
    println!("{} points", board.0);
}
