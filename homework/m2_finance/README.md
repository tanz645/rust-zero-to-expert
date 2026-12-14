# 🏠 Module 2 homework · Personal finance calculator

After [Day 17](../../day017_unit_converter), you know Rust's number types, how to convert between them, and how to keep them from overflowing.
Now use them for money: savings that grow, a loan's monthly payment, and a bank balance that can't go below zero.

Everything you need is from Modules 1 and 2 (Days 4 to 17), plus one new float method, `powi`:
**`x.powi(n)` multiplies `x` by itself `n` times**, so `1.05_f64.powi(3)` is 1.05 × 1.05 × 1.05.
It's a method like `round` from Day 15, and `n` must be an `i32`.

[`src/main.rs`](src/main.rs) has the numbers as constants, and two functions that give the wrong answers on purpose.
The tests in [`tests/finance.rs`](tests/finance.rs) tell you when you're done.

## The spec

When it's done, `cargo run -p m2_finance` prints:

```text
======= FINANCE CALCULATOR ========
Savings: 1000.00 at 5.0% for 10 years
  balance after 10 years    1628.89
  interest earned            628.89
Loan: 200000.00 at 6.0% for 30 years
  monthly payment           1199.10
  total paid              431676.38
  total interest          231676.38
Bank account, in cents (u32): 50000
  withdraw 20000: Some(30000)
  withdraw 80000: None
  deposit u32::MAX: None
```

1. **Compound interest.** `compound` works out *simple* interest: only the first 1000 earns 5% a year, so it says 1500.00.
   With compound interest, the interest stays in the account and earns interest too. Every year the money is multiplied by 1.05:

   `balance = principal × (1 + rate)^years`, which in Rust is `principal * (1.0 + rate).powi(years as i32)`.

   `years` is a `u32` (it can't be negative), so cast it to the `i32` that `powi` wants.
2. **Interest earned:** the balance after 10 years, minus what you put in. Its label is 22 wide and its number 11 wide, like the line above.
3. **The monthly payment.** A loan is paid back in equal monthly payments, which cover the interest and some of the loan.
   With `r` the interest for one month and `n` the number of months:

   ```text
   r       = yearly_rate / 12
   n       = years × 12
   g       = (1 + r)^n
   payment = principal × r × g / (g − 1)
   ```

4. **Total paid and total interest:** the payment times the number of months, and that minus the loan.
   The months are a whole number and the payment is a float: cast before you multiply.
5. **A bank account, in cents.** Money in a bank is counted in whole cents, so it's a `u32`: `let balance: u32 = 50_000;`.
   Withdraw 20000 and 80000 with `checked_sub`, and deposit `u32::MAX` with `checked_add`. Print what each one gives back with `{:?}`.
   Like on Day 11: `Some(answer)` when it fits, `None` when the bank should say no.

Let Rust work out every number: don't type the answers.

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 6 tests pass | `cargo test -p m2_finance` |
| ✅ The right types | Money that grows is an `f64`, years and months are `u32`, cents are a `u32`, and every cast is written with `as` | Read your code: is each type the one that fits? |
| ✅ Clean | No warnings, and clippy is happy | `cargo clippy -p m2_finance -- -D warnings` |
| ✅ Tidy | Formatted the Rust way | `cargo fmt -p m2_finance`, then `cargo fmt --check -p m2_finance` |
| ✅ Documented | A `///` comment on each function, saying what it gives back | Read it back: would a stranger understand it? |

## If you get stuck

- *expected `i32`, found `u32`* at `powi`: cast the years, `years as i32`.
- *no method named `pow` found for type `f64`*: for a float with a whole-number power, it's `powi`.
- *cannot multiply `f64` by `u32`*: cast the months, `(LOAN_YEARS * 12) as f64`.
- *cannot divide `f64` by `{integer}`*: write `12.0`, not `12`.
- *`Option<u32>` doesn't implement `std::fmt::Display`*: print `Some` and `None` with `{:?}`.
- *attempt to subtract with overflow* when you run it: you wrote `balance - 80_000`. A `u32` can't go below 0. Use `checked_sub`.
- Your payment is close but not 1199.10: check that `r` is the **monthly** rate, and that `n` counts **months**, not years.

Solutions are published on the `solutions` branch 7 days after the Day 17 video.
