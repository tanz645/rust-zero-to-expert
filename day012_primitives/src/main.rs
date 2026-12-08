//! Day 12 · Floats, bool & char
//! Decimals, true or false, and single characters. Check your work with:  cargo test -p day012_primitives

fn main() {
    // Warm-up · cargo run: this doesn't compile, because an integer is multiplied by a float.
    //           Make celsius a float, so it prints  20 °C = 68 °F
    let celsius = 20;
    let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
    println!("{celsius} °C = {fahrenheit} °F");

    // 1 · Convert body temperature to Celsius: subtract 32, times 5, divided by 9.
    //     Then print it with one digit after the point, with {body_c:.1}
    let body_f = 98.6;
    let body_c = body_f;
    println!("{body_f} °F = {body_c} °C");

    // 2 · It's picnic weather when it's warmer than 20 °C and it's not raining.
    //     Work it out with  >  &&  and  !
    let today = 23.5;
    let raining = false;
    let picnic = false;
    println!("{today} °C, raining: {raining}, picnic: {picnic}");

    // 3 · A grade is one character. Make it a char (single quotes),
    //     and work out top: is the grade 'A'?
    let grade = "A";
    let top = false;
    println!("grade: {grade}, top grade: {top}");

    // Challenge · file permissions as bits: read, write and run.
    let read = 0b100;
    let write = 0b010;
    let run = 0b001;
    println!("read {read:03b}, write {write:03b}, run {run:03b}");
    //   Join read and run with  |  then test for run with  &
    let perms = 0;
    let can_run = false;
    println!("perms: {perms:03b}, can run: {can_run}");
}
