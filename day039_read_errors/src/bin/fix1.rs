// Number 1 · Warm-up. It should print:
//   display: 20
//   now: 25
// Read the error first: where's the loan, where's the problem, and where's the last use?
fn main() {
    let mut temperature = 20;
    let display = &temperature;
    temperature = 25;
    println!("display: {display}");
    println!("now: {temperature}");
}
