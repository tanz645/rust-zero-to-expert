# Day 29 · Math toolkit

▶ Video: [Day 29 on YouTube](https://www.youtube.com/watch?v=fmYALU8ICAQ) · 📘 The Book: [Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)

Small functions that each answer one question about numbers.
[`src/main.rs`](src/main.rs) has `is_prime` from the video, with one line missing, and four tools for you to build.
Find the idea by hand first, then write the Rust. The tests in [`tests/toolkit.rs`](tests/toolkit.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day029_math_toolkit` | It doesn't compile: *expected `bool`, found `()`*. `is_prime` has no answer after the loop |
| ● ● ○ Practice | `cargo run -p day029_math_toolkit` | `power(2, 10)` is 1024, and `power(7, 0)` is 1 |
| ● ● ○ Practice | | `count_divisors`: how many numbers divide `n`? |
| ● ● ○ Practice | | `next_prime`: the next prime number after `n`, with the help of `is_prime` |
| ● ● ● Challenge | `cargo test -p day029_math_toolkit` | `gcd`, but fast, even for numbers around 2 billion. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day029_math_toolkit
```

When it's all done, `cargo run -p day029_math_toolkit` prints:

```text
is 1 prime? false
is 91 prime? false
is 97 prime? true
2 to the power of 10: 1024
5 to the power of 3: 125
7 to the power of 0: 1
12 has 6 divisors
13 has 2 divisors
1 has 1 divisors
the next prime after 13: 17
the next prime after 20: 23
the next prime after 89: 97
gcd of 48 and 18: 6
gcd of 5 and 7: 1
gcd, huge numbers: 500000000
```

## The fast gcd, step by step

The gcd (greatest common divisor) is the biggest number that divides both numbers.
The video tries every number, one by one. For 2 billion, that takes far too long.

This idea is called Euclid's algorithm, and it's more than 2000 years old:

1. Divide the first number by the second one, and look only at the remainder.
2. The second number becomes the first one, and the remainder becomes the second one.
3. Do it again, until the second number is 0. Then the first number is the answer.

| Round | First | Second | Remainder |
|---|---|---|---|
| 1 | 48 | 18 | 48 % 18 = 12 |
| 2 | 18 | 12 | 18 % 12 = 6 |
| 3 | 12 | 6 | 12 % 6 = 0 |
| done | **6** | 0 | |

It's a window with two numbers that moves, just like Fibonacci in the video.

## If you get stuck

- *expected `bool`, found `()`* (E0308): the loop is over, and nobody divided `n`. So what's the answer?
- `power(7, 0)` has to be 1. What does the product start with?
- *attempt to calculate the remainder with a divisor of zero*: don't start your range at 0. Nothing can be divided by 0.
- `next_prime(13)` gives 13? It has to be bigger than `n`, so start with `n + 1`.
- *cannot assign to immutable argument* (E0384): copy it first, for example with `let mut first = a;`.
- The gcd is wrong? Find the remainder first, before you change anything. It's the same trap as in "Why we need next".
- *The program didn't finish in 5 seconds*: a loop has no way out, `is_prime` says `false` for every number, or `gcd` still tries every number.

Solutions are published on the `solutions` branch 7 days after the video.
