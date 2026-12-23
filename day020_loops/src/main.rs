//! Day 20 · loop, labels & break
//! Loops that hand back an answer. Check your work with:  cargo test -p day020_loops
//! If a program never stops, press Ctrl+C.

fn main() {
    // Warm-up · cargo run: this doesn't compile, because one label is misspelled.
    let mut floor = 0;
    let mut room;
    'hotel: loop {
        floor += 1;
        room = 0;
        loop {
            room += 1;
            if floor == 3 && room == 2 {
                break 'hotle;
            }
            if room == 4 {
                break;
            }
        }
    }
    println!("key: floor {floor}, room {room}");

    // 1 · This adds up 1 to 10. Skip the multiples of 3 with  continue
    //     A number is a multiple of 3 when  n % 3 == 0
    let mut sum = 0;
    let mut n = 0;
    loop {
        n += 1;
        if n > 10 {
            break;
        }
        sum += n;
    }
    println!("sum without threes: {sum}");

    // 2 · Find the first number that both 7 and 13 divide: try 1, 2, 3 and so on. Use  break n
    //     so the loop hands it back:  let first = loop { ... };
    let first = 0;
    println!("7 and 13 divide {first}");

    // Challenge · Two numbers from 1 to 9: multiplied they make 24, added they make 10.
    //     Search with a loop inside a loop. When you find them, leave both loops
    //     with a label, and hand back the tuple (a, b), with the smaller number first.
    let pair = (0, 0);
    println!("24 and 10: {} and {}", pair.0, pair.1);
}
