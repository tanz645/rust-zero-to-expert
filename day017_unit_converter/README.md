# Day 17 · 🛠 Build: a unit converter

▶ Video: [Day 17 on YouTube](https://www.youtube.com/watch?v=nZ1KaEOMEak) · 📘 The Book: [Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) · 📘 The Book: [Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)

Module 2, put together: constants, floats, tuples, arrays and `as`, in one small program.
[`src/main.rs`](src/main.rs) is the converter from the video, with an oven that doesn't compile, two functions to finish,
a row to add, and US speed limits to convert. The tests in [`tests/unit_converter.rs`](tests/unit_converter.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day017_unit_converter` | It doesn't compile: *mismatched types*, *expected `f64`, found integer*. Find the whole number and make it a float |
| ● ● ○ Practice | `cargo run -p day017_unit_converter` | Finish `lb_to_kg` and `f_to_c` |
| ● ● ○ Practice | | Add a row for a marathon, 42.195 km, as a tuple |
| ● ● ● Challenge | `cargo test -p day017_unit_converter` | Write `mi_to_km`. Turn three US speed limits into km/h: round each one, then cast it with `as i32`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day017_unit_converter
```

When it's all done, `cargo run -p day017_unit_converter` prints:

```text
======== UNIT CONVERTER =========
Bike ride     25.0 km =   15.5 mi
Backpack      12.0 kg =   26.5 lb
Oven         180.0 °C =  356.0 °F
Bowling ball  16.0 lb =    7.3 kg
Fever        102.2 °F =   39.0 °C
Marathon      42.2 km =   26.2 mi
-------- US SPEED LIMITS --------
[55.0, 65.0, 70.0] mph = [89, 105, 113] km/h
```

## Module 2 in one table

| Code | Day | Meaning |
|---|---|---|
| `const KM_PER_MILE: f64 = 1.609_344;` | 16 | A number with a meaning gets a name: capitals, and a type. Underscores are only for reading (day 15) |
| `fn km_to_mi(km: f64) -> f64 { km / KM_PER_MILE }` | 13 | A function takes an `f64`, and `-> f64` says it gives back an `f64`: its last line, with no semicolon. Functions get their own lesson on day 26 |
| `let (what, km) = ("Marathon", 42.195);` | 13 | A tuple, taken apart into two names. Writing `let (what, …)` again shadows `what` (day 10) |
| `{what:12}{km:6.1}` | 6 | Text 12 wide, on the left. A number 6 wide, on the right, with one decimal |
| `180.0`, not `180` | 12 | A function that takes an `f64` needs a float. Rust never turns an integer into a float for you |
| `mph[0]` | 14 | The first value in an array. Indexes start at 0 |
| `74.56 as i32` | 15 | `74`: `as` cuts off the part after the point |
| `74.56_f64.round() as i32` | 15 | `75`: round first, then cast |

- *mismatched types*, *expected `f64`, found integer*: a whole number went where a float should be. Write it with a point: `180.0`.
- *expected `f64`, found `()`*: the last line of a function has a semicolon. Take it away, so the function gives the value back. Day 18 shows why.
- *no method named `round` found for type `i32`*: you cast first. Round the float, then cast: `x.round() as i32`.
- *this operation will panic at runtime*, *index out of bounds*: an array of 3 has the indexes 0, 1 and 2.

🏠 **Module 2 homework:** a personal finance calculator, on your own. See [`homework/m2_finance`](../homework/m2_finance).

Solutions are published on the `solutions` branch 7 days after the video.
