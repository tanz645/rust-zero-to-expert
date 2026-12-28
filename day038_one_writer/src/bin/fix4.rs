// Number 4 · It should print:
//   10 + 5 = 15
// We need the old number and the new one in the same line, so changing the order doesn't help.
// But it's only a number. What happens to a number when you don't write the &?
fn add_five(points: &mut i32) {
    *points += 5;
}

fn main() {
    let mut points = 10;
    let old = &points;
    add_five(&mut points);
    println!("{old} + 5 = {points}");
}
