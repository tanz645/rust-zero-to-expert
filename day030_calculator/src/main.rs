//! Day 30 · Calculator
//! The calculator from the video, and four ideas to make it better. Check your work with:  cargo test -p day030_calculator

fn read_line() -> String {
    match std::io::stdin().lines().next() {
        Some(Ok(text)) => text,
        _ => panic!("nothing to read"),
    }
}

fn read_number() -> f64 {
    loop {
        println!("Number?");
        if let Ok(number) = read_line().parse::<f64>() {
            return number;
        }
    }
}

fn read_operator() -> char {
    loop {
        println!("+ - * / % c u or q?");
        if let Ok(op) = read_line().parse::<char>() {
            return op;
        }
    }
}

// Warm-up · cargo run: this doesn't compile. What about every other character?
// 1 · Nobody divides by zero: print "Can't divide by zero", and keep the total.
// 2 · % is the remainder: 17 % 5 is 2. And 17 % 0? The same message as for 17 / 0.
fn calculate(total: f64, op: char, number: f64) -> f64 {
    match op {
        '+' => total + number,
        '-' => total - number,
        '*' => total * number,
        '/' => total / number,
    }
}

// 3 · c is for clear: the total goes back to 0. Print it, and don't ask for a number.
// Challenge · u is for undo: take back the last calculation, and print the total. c counts too.
fn main() {
    let mut total = read_number();
    loop {
        let op = read_operator();
        if op == 'q' {
            println!("Bye!");
            break;
        }
        total = calculate(total, op, read_number());
        println!("= {total}");
    }
}
