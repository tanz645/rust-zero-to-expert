//! Day 25 · Build a guessing game
//! Finish the game, one task at a time. Check your work with:  cargo test -p day025_guessing_game

fn main() {
    // Warm-up · cargo run: this doesn't compile, because the crate  rand  is missing. Add it with
    //           cargo add rand@0.10 -p day025_guessing_game
    let secret: u32 = rand::random_range(1..=100);

    println!("Guess my number, from 1 to 100!");
    // This line helps you while you build. Delete it when your game is finished.
    println!("(psst: it's {secret})");

    for line in std::io::stdin().lines() {
        let Ok(text) = line else { break };

        // 1 · Turn the text into a number, with  text.parse::<u32>()  and  let … else
        //     When it isn't a number, print  "Please type a number"  and go on to the next line.
        //     Then you don't need this line anymore:
        println!("You typed {text}");

        // 2 · A guess has to be from 1 to 100. For 0, or 500, print  "From 1 to 100, please"
        //     and go on to the next line

        // 3 · Compare the guess with the secret, and print  "Too small"  or  "Too big"
        //     When it's right, print  "You win!"  and leave the loop

        // Challenge · Only 7 tries. Count every guess from 1 to 100, and nothing else.
        //     When the player wins, print  "You win! Tries: 4"
        //     After 7 wrong guesses, print  "Game over! It was 37"  and leave the loop
    }
}
