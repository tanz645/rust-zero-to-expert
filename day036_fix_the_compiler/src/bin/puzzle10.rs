// Puzzle 10 · Challenge. It should print:
//   Ada: 2
//   Bob: 1
//   the winner is Ada
// No clone, please. You can change the functions, too.
struct Player {
    name: String,
    points: i32,
}

fn win(mut player: Player) -> Player {
    player.points += 1;
    player
}

fn show(player: Player) {
    println!("{}: {}", player.name, player.points);
}

fn main() {
    let ada = Player {
        name: String::from("Ada"),
        points: 0,
    };
    let bob = Player {
        name: String::from("Bob"),
        points: 0,
    };
    win(ada);
    win(ada);
    win(bob);
    show(ada);
    show(bob);
    println!("the winner is {}", ada.name);
}
