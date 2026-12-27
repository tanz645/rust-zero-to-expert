//! Module 4 homework · Tic-tac-toe for two players
//! Read README.md for the spec. Check your work with:  cargo test -p m4_tictactoe

fn read_line() -> String {
    match std::io::stdin().lines().next() {
        Some(Ok(text)) => text,
        _ => panic!("nothing to read"),
    }
}

// A square shows its number, until a player takes it.
fn show(board: [char; 9]) {
    println!("{} | {} | {}", board[0], board[1], board[2]);
    println!("{} | {} | {}", board[3], board[4], board[5]);
    println!("{} | {} | {}", board[6], board[7], board[8]);
}

// 3 · This only looks at the first row. There are 8 ways to win.
fn has_won(board: [char; 9], player: char) -> bool {
    board[0] == player && board[1] == player && board[2] == player
}

fn main() {
    let board = ['1', '2', '3', '4', '5', '6', '7', '8', '9'];
    show(board);
    println!("X, choose a square:");
    let text = read_line();
    // 1 · Turn the text into a number, and put an X on that square. See the README.
    println!("You typed {text}. Has X won? {}", has_won(board, 'X'));
}
