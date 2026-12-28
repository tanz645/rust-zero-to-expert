// Number 1 · Warm-up. It should print:
//   before: Hi
//   after: Hi!
// No clone, please. The reader reads too late: which line has to move up?
fn main() {
    let mut notes = String::from("Hi");
    let reader = &notes;
    notes.push('!');
    println!("before: {reader}");
    println!("after: {notes}");
}
