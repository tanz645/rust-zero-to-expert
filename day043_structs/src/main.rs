//! Day 43 · Structs
//! Your own types. Check your work with:  cargo test -p day043_structs

struct Book {
    title: String,
    pages: i32,
}

struct Person {
    name: String,
    age: i32,
}

struct Player {
    name: String,
    points: i32,
    lives: i32,
}

struct Sound {
    volume: i32,
    bass: i32,
    muted: bool,
}

struct Point {
    x: i32,
    y: i32,
}

struct Rectangle {
    start: Point,
    end: Point,
}

// Warm-up · cargo run: this doesn't compile. The book is missing something: it has 412 pages.
fn warm_up() {
    let book = Book {
        title: String::from("Dune"),
    };
    println!("book: {}, {} pages", book.title, book.pages);
}

// 1 · It's a birthday! Make the person one year older.
fn birthday(person: &mut Person) {
    println!("happy birthday, {}!", person.name);
}

// 2 · Every new player starts with 0 points and 3 lives. The name comes from outside.
fn new_player(name: String) -> Player {
    println!("a new player: {name}");
    Player {
        name: String::from("nobody"),
        points: 99,
        lives: 99,
    }
}

// 3 · Give back the same sound, but with muted: true. Only write the field that's different,
// and take the rest with two dots.
fn mute(normal: Sound) -> Sound {
    normal
}

// Challenge · Does the point lie inside the room? A point on the wall is inside, too.
// Look at x and at y: neither can be too small or too big.
fn is_inside(room: &Rectangle, point: &Point) -> bool {
    room.start.x == point.x
}

fn main() {
    warm_up();

    let mut ada = Person {
        name: String::from("Ada"),
        age: 36,
    };
    birthday(&mut ada);
    println!("birthday: {} is {}", ada.name, ada.age);

    let bob = new_player(String::from("Bob"));
    println!(
        "player: {}, {} points, {} lives",
        bob.name, bob.points, bob.lives
    );

    let cleo = new_player(String::from("Cleo"));
    println!(
        "player: {}, {} points, {} lives",
        cleo.name, cleo.points, cleo.lives
    );

    let quiet = mute(Sound {
        volume: 70,
        bass: 5,
        muted: false,
    });
    println!("sound: {}, {}, {}", quiet.volume, quiet.bass, quiet.muted);

    let room = Rectangle {
        start: Point { x: 1, y: 2 },
        end: Point { x: 6, y: 5 },
    };
    println!("room: from {}, {}", room.start.x, room.start.y);
    println!("room: to {}, {}", room.end.x, room.end.y);
    println!("inside 3, 4: {}", is_inside(&room, &Point { x: 3, y: 4 }));
    println!("inside 1, 5: {}", is_inside(&room, &Point { x: 1, y: 5 }));
    println!("inside 0, 3: {}", is_inside(&room, &Point { x: 0, y: 3 }));
    println!("inside 7, 3: {}", is_inside(&room, &Point { x: 7, y: 3 }));
    println!("inside 3, 1: {}", is_inside(&room, &Point { x: 3, y: 1 }));
    println!("inside 3, 6: {}", is_inside(&room, &Point { x: 3, y: 6 }));
}
