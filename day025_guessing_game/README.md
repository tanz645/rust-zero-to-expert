# Day 25 · Build a guessing game

▶ Video: [Day 25 on YouTube](https://www.youtube.com/watch?v=-g3SH7DWd7Y) · 📖 Rust by Example: [Dependencies](https://doc.rust-lang.org/rust-by-example/cargo/deps.html) · 📘 The Book: [Programming a guessing game](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html) · 📦 The crate: [rand](https://crates.io/crates/rand)

The computer picks a secret number, and you have to find it.
[`src/main.rs`](src/main.rs) already reads what the player types. You turn it into a game, one task at a time.
The tests in [`tests/guessing_game.rs`](tests/guessing_game.rs) really play your game, and tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day025_guessing_game` | It doesn't compile: *cannot find module or crate `rand`*. Add the crate with the command below |
| ● ● ○ Practice | `cargo run -p day025_guessing_game` | Turn the text into a number, with `parse` and `let … else`. *Please type a number* when it isn't one |
| ● ● ○ Practice | | A guess has to be from 1 to 100. For 0, or 500: *From 1 to 100, please* |
| ● ● ○ Practice | | Too small, too big, or you win |
| ● ● ● Challenge | `cargo test -p day025_guessing_game` | Only 7 tries, and only real guesses count. All 6 tests pass |

The warm-up command. The `-p` part says which exercise in this repo gets the crate, and `@0.10` picks the same version as the video:

```bash
cargo add rand@0.10 -p day025_guessing_game
```

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day025_guessing_game
```

A finished game looks like this. The lines with a `>` are what the player types (you won't see the `>` on your screen):

```text
Guess my number, from 1 to 100!
> hello
Please type a number
> 500
From 1 to 100, please
> 50
Too small
> 75
Too big
> 62
You win! Tries: 3
```

And after 7 wrong guesses, the last line is `Game over! It was 37`, with the real secret.

**Stuck in a running game?** Stop it with Ctrl+C.

## How it works

| Code | What it does |
|---|---|
| `std::io::stdin().lines()` | Reads what you type: one line, every time you press Enter |
| `let Ok(text) = line else { break };` | `Ok` is a box like `Some`: reading worked, and the text is inside |
| `text.parse::<u32>()` | Tries to make a number: `Ok(50)` for `50`, and an `Err` for `hello` |
| `rand::random_range(1..=100)` | A random number from 1 to 100, from the crate `rand` |
| `continue;` and `break;` | Wait for the next line, or end the game |

You'll learn much more about `Ok` and `Err` on Day 86, and about crates on Day 59.

## If you get stuck

- *cannot find module or crate `rand`* (E0433): run the `cargo add` command above. It needs the internet, once.
- *type annotations needed* (E0284): say which number you want, `parse::<u32>()`.
- *can't compare `String` with …* (E0277): what you typed is text. Compare the number that `parse` gave you.
- *`else` clause of `let...else` does not diverge* (E0308): end the else with `continue;`.
- *comparison operators cannot be chained*: write two checks with "or", `guess == 0 || guess > 100`.
- *These hints can't be right*: look at `<` and `>`. When the guess is smaller than the secret, it's too small.
- *Only guesses from 1 to 100 count as a try*: put `tries += 1;` after both checks.
- *The seventh guess gets a hint too*: put the `if tries == 7` after the `match`.

Solutions are published on the `solutions` branch 7 days after the video.

🏠 **Module 3 homework:** an ATM simulator, on your own. See [`homework/m3_atm`](../homework/m3_atm).
