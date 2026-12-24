//! Day 22 · match
//! One value, one arm for each case. Check your work with:  cargo test -p day022_match

fn main() {
    // Warm-up · cargo run: this doesn't compile, because the match doesn't cover every number.
    //           Add an arm for all the others. It should give back  "no medal"
    let place = 4;
    let medal = match place {
        1 => "gold",
        2 => "silver",
        3 => "bronze",
    };
    println!("place {place}: {medal}");

    // 1 · What does an HTTP status code mean? Use a match with ranges:
    //     100 to 199 is "information", 200 to 299 is "success", 300 to 399 is "redirect",
    //     400 to 499 is "client error", 500 to 599 is "server error".
    //     Any other number is "not a status code"
    for code in (100..=600).step_by(100) {
        let meaning = "?";
        println!("{code}: {meaning}");
    }

    // 2 · A small y or a capital Y means "yes". A small n or a capital N means "no".
    //     Any other key is "try again". Use a match, with a bar for or:  'y' | 'Y'
    let key = 'Y';
    let answer = "?";
    println!("{key} means {answer}");

    // Challenge · Rock, paper, scissors: 1 is rock, 2 is paper, 3 is scissors.
    //     Rock beats scissors, scissors beats paper, and paper beats rock.
    //     The loops play all nine games. Match on the tuple (you, me), and give back
    //     "a draw", "you win" or "I win"
    for you in 1..=3 {
        for me in 1..=3 {
            let result = "?";
            println!("you {you}, me {me}: {result}");
        }
    }
}
