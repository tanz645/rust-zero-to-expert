//! Day 37 · References and borrowing
//! Lend your songs, and keep them. Check your work with:  cargo test -p day037_borrow

struct Song {
    title: String,
    artist: String,
    seconds: i32,
}

// Warm-up · cargo run: this doesn't compile. play takes the song, but we want to hear it twice.
// Let play only borrow the song: one & in play, and one in each call.
fn play(song: Song) {
    println!("playing: {}", song.title);
}

fn warm_up() {
    let song = Song {
        title: String::from("Hello Rust"),
        artist: String::from("The Crabs"),
        seconds: 200,
    };
    play(song);
    play(song);
}

// 1 · This works, but it takes the song, and gives it back in a tuple. That's a lot of writing!
// Rewrite it: it should only borrow the song, and only the number comes back. Then change main, too.
fn minutes(song: Song) -> (Song, i32) {
    let m = song.seconds / 60;
    (song, m)
}

// 2 · Are these two songs by the same artist?
fn same_artist(a: &Song, b: &Song) -> bool {
    a.artist == b.title
}

// 3 · How many seconds is the whole list? Use a loop.
fn total(list: &[Song; 3]) -> i32 {
    list[0].seconds
}

// Challenge · Give back the title of the longest song in the list.
// You've only borrowed the songs, so you can't take the title out. What can you give back instead?
fn longest(list: &[Song; 3]) -> String {
    format!("not {}", list[0].title)
}

fn main() {
    warm_up();
    let song = Song {
        title: String::from("Long Road"),
        artist: String::from("Ada"),
        seconds: 250,
    };
    let (song, m) = minutes(song);
    println!("minutes: {} {m}", song.title);
    let second = Song {
        title: String::from("Big Sky"),
        artist: String::from("Bob"),
        seconds: 415,
    };
    let third = Song {
        title: String::from("Short One"),
        artist: String::from("Ada"),
        seconds: 95,
    };
    println!("same artist: {}", same_artist(&song, &second));
    println!("same artist: {}", same_artist(&song, &third));
    let list = [song, second, third];
    println!("total: {} seconds", total(&list));
    println!("longest: {}", longest(&list));
    println!("still here: {}", list[0].title);
}
