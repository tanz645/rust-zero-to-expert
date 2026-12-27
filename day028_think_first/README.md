# Day 28 · Think first

▶ Video: [Day 28 on YouTube](https://www.youtube.com/watch?v=tDYcW3681DY) · 📘 The Book: [Control flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)

Don't start with code. Solve the problem by hand, write the steps in plain words, and then turn each line into Rust.
[`src/main.rs`](src/main.rs) has five small problems. The first one is nearly done, and the steps for the second one are ready.
The tests in [`tests/think.rs`](tests/think.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day028_think_first` | It doesn't compile: *cannot assign twice*. One word is missing |
| ● ● ○ Practice | `cargo run -p day028_think_first` | `count_digits`: the steps are there. Turn them into Rust |
| ● ● ○ Practice | | `biggest_digit`: finish the steps first |
| ● ● ○ Practice | | `weeks_to_save`: write your own steps |
| ● ● ● Challenge | `cargo test -p day028_think_first` | `steps_to_one`: halve it, or times 3 plus 1. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day028_think_first
```

When it's all done, `cargo run -p day028_think_first` prints:

```text
digit sum of 472: 13
digit sum of 90210: 12
7 has 1 digits
472 has 3 digits
90210 has 5 digits
biggest digit of 472: 7
biggest digit of 90210: 9
biggest digit of 118: 8
price 60: 3 weeks
price 100: 4 weeks
price 101: 5 weeks
from 1 to 1: 0 steps
from 6 to 1: 8 steps
from 7 to 1: 16 steps
from 27 to 1: 111 steps
```

## The five steps

| Step | Ask yourself |
|---|---|
| 1. Understand | What goes in? What comes out? Write down examples with their answers |
| 2. Do it by hand | How do I get the answer on paper? What do I do again and again? |
| 3. Write the steps | One short line in plain words for each thing |
| 4. Turn them into Rust | Which line do I know already? Start with that one |
| 5. Check it | Do I get the answers from step 1? |

Two tricks for digits: `472 % 10` is 2, the last digit. `472 / 10` is 47, the number without its last digit.

## If you get stuck

- *cannot assign twice to immutable variable* (E0384): the variable changes, so it needs `mut`.
- *cannot assign to immutable argument `number`* (E0384): copy it first, with `let mut left = number;`, and change the copy.
- *The program never stopped*: something in the loop has to change until the loop can end. Did you take the last digit away?
- In the challenge, use `if` and `else`. With two separate `if`s, a halved number can be odd, and the second `if` changes it again in the same round.
- The answer is wrong? Print the variables in every round, and compare them with your work by hand.

Solutions are published on the `solutions` branch 7 days after the video.
