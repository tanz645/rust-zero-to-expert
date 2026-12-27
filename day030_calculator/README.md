# Day 30 · Calculator (Phase 1 checkpoint)

▶ Video: [Day 30 on YouTube](https://www.youtube.com/watch?v=Tf-zokDLkeQ) · 📘 The Book: [Common programming concepts](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)

The calculator from the video. You type, and it answers.
[`src/main.rs`](src/main.rs) has the whole program, with one arm missing. Fix it, then give it four new ideas.
The tests in [`tests/calculator.rs`](tests/calculator.rs) really type on the keyboard of your program, and compare what it prints.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day030_calculator` | It doesn't compile: *non-exhaustive patterns*. One arm is missing in `calculate` |
| ● ● ○ Practice | `cargo run -p day030_calculator` | Nobody divides by zero: print `Can't divide by zero`, and keep the total |
| ● ● ○ Practice | | `%` for the remainder: 17 % 5 is 2. For 17 % 0, print the same message |
| ● ● ○ Practice | | `c` for clear: the total goes back to 0 |
| ● ● ● Challenge | `cargo test -p day030_calculator` | `u` for undo: take back the last calculation. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day030_calculator
```

## How it should work

The question already shows all the keys. The lines with a `>` are what you type (you won't see the `>` on your screen):

```text
Number?
> 10
+ - * / % c u or q?
> +
Number?
> 5
= 15
+ - * / % c u or q?
> u
= 10
+ - * / % c u or q?
> c
= 0
+ - * / % c u or q?
> u
= 10
+ - * / % c u or q?
> q
Bye!
```

- `c` and `u` don't need a number. They print the new total, and the calculator asks for the next operator.
- `u` takes back one step, and `c` counts as a step too. When there's nothing to take back, the total stays the same.
- An answer that isn't a number, or an operator with more than one character, is asked again. The starter already does that.

## If you get stuck

- *non-exhaustive patterns* (E0004): what should happen with every other character? Then the total stays the same.
- *unreachable pattern*, or it still says `inf`: the arm with the guard has to come before the other `'/'` arm.
- `= NaN` for 17 % 0: that means "not a number". The guard is missing for `%`. One arm can take both: `'/' | '%' if …`.
- It asks `Number?` after `c`: the program still calls `read_number()`. Look at how `q` does it, before that line.
- *cannot assign twice to immutable variable* (E0384): the variable changes now, so it needs `mut`.
- Undo gives the new total: save the old one **before** you calculate. It's the same trap as in "Why we need next" on Day 29.
- *nothing to read* in a test: your program asked one question too many.

## Homework

This is the end of Module 4, so there are two small projects to do on your own:

- [Tic-tac-toe for two players](../homework/m4_tictactoe)
- [Number converter](../homework/m4_converter): decimal, binary and hex

Solutions are published on the `solutions` branch 7 days after the video.
