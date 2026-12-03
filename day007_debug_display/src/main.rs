// Day 7 · Debug vs Display
// Print your own types for programmers ({:?}) and for users ({}).
// Check your work with:  cargo test -p day007_debug_display

use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

// 2 · Write Display for Point here, so {home} prints  (3, -2)
//     The template:
//       impl fmt::Display for NAME {
//           fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//               write!(f, "TEXT", VALUES)
//           }
//       }

struct Temperature {
    celsius: f64,
}

// 4 · Write Display for Temperature here: one decimal, then °C, like  21.5°C

struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        for (index, number) in self.0.iter().enumerate() {
            if index != 0 {
                write!(f, ", ")?;
            }
            // Challenge · show the position too, so the list prints
            //             [0: 9, 1: 7, 2: 10]
            write!(f, "{number}")?;
        }
        write!(f, "]")
    }
}

fn main() {
    let home = Point { x: 3, y: -2 };
    let today = Temperature { celsius: 21.456 };
    let scores = List(vec![9, 7, 10]);

    // Given · the values one by one, with a dot. Keep these two lines.
    println!("x is {}, y is {}", home.x, home.y);
    println!("celsius is {}", today.celsius);

    // Warm-up · this line doesn't compile. Read the help line, then fix it
    //           so it prints  Point { x: 3, y: -2 }
    println!("{home:?}");

    // 1 · Pretty print home with Debug, on 4 lines.

    // 2 · Write Display for Point (above main), then print home:  (3, -2)

    // 3 · Print today with Debug:  Temperature { celsius: 21.456 }

    // 4 · Write Display for Temperature (above main), then print today:  21.5°C

    // Challenge · change Display for List (above main).
    println!("{scores}");
}
