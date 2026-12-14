//! Day 15 · Casting, literals, inference & aliases
//! Turning one number type into another. Check your work with:  cargo test -p day015_casting

fn main() {
    // Warm-up · cargo run: this doesn't compile, because an integer is multiplied by a float.
    //           Fix it with as: turn tickets into an f64 before you multiply.
    let tickets = 3;
    let price = 12.5;
    let cost = tickets * price;
    println!("cost: {cost}");

    // 1 · Predict these three casts, without running them:
    //         9.8 as i32        260i32 as u8        -2i32 as u8
    //     (i32 after a number makes it an i32, like 255u8 in the video.)
    //     Write your three answers in the tuple, in that order.
    let guesses: (i32, u8, u8) = (0, 0, 0);
    println!("guesses: {guesses:?}");

    // 2 · 30 points in 4 games. This prints 7, a whole number.
    //     Work out the exact average as an f64: cast both numbers before you divide.
    let points = 30;
    let games = 4;
    let average = points / games;
    println!("average: {average}");

    // 3 · Give two types a name with type, above fn main: Celsius for f64, and Seat for (u8, u8).
    //     Then write Celsius and Seat here, in place of f64 and (u8, u8).
    let today: f64 = 21.5;
    let seat: (u8, u8) = (2, 3);
    println!("today: {today} degrees, seat: {seat:?}");

    // Challenge · a secret code. Turn the letter into its number with as u8, add 3,
    //             and turn that number back into a letter with as char.
    let letter = 'R';
    let secret = letter;
    println!("secret: {letter} becomes {secret}");
}
