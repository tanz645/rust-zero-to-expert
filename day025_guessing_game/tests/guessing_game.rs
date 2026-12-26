//! Checks for the Day 25 exercise. Run them from the repo folder:
//!
//!     cargo test -p day025_guessing_game
//!
//! These tests start your game and really play it: they type a guess, and read the answer.
//! Don't change this file. Change `src/main.rs` until every test passes.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

/// The exercise file, read as text so the tests can see how you worked it out.
const SOURCE: &str = include_str!("../src/main.rs");

const HELLO: &str = "Guess my number, from 1 to 100!";
const NUMBER: &str = "Please type a number";
const RANGE: &str = "From 1 to 100, please";

/// One running game. The program is stopped when the game goes out of scope.
struct Game {
    child: Child,
    keyboard: Option<ChildStdin>,
    screen: Receiver<String>,
}

impl Drop for Game {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Game {
    /// Starts the program, and checks its first line.
    fn start() -> Game {
        let mut child = Command::new(env!("CARGO_BIN_EXE_day025_guessing_game"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("could not run the program");
        let stdout = child.stdout.take().expect("could not read the output");
        let keyboard = child.stdin.take();
        let (send, screen) = channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        let game = Game {
            child,
            keyboard,
            screen,
        };
        assert_eq!(
            game.read().as_deref(),
            Some(HELLO),
            "\nThe first line should be: {HELLO}\n"
        );
        game
    }

    /// The next line on the screen, without the "(psst: …)" helper. None when the program has ended.
    fn read(&self) -> Option<String> {
        loop {
            match self.screen.recv_timeout(Duration::from_secs(5)) {
                Ok(line) if line.starts_with("(psst") => continue,
                Ok(line) => return Some(line),
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return None,
                Err(_) => panic!(
                    "\nThe game was silent for 5 seconds. Every line that's typed needs an answer.\n"
                ),
            }
        }
    }

    /// Types one line, and returns the answer.
    fn answer(&mut self, text: &str) -> String {
        let keyboard = self.keyboard.as_mut().expect("the keyboard is connected");
        let typed = writeln!(keyboard, "{text}");
        match self.read() {
            Some(line) if typed.is_ok() => line,
            _ => panic!("\nThe game was already over when the test typed {text}.\n"),
        }
    }

    /// After the last line: the program should end by itself.
    fn expect_the_end(&self, why: &str) {
        match self.screen.recv_timeout(Duration::from_secs(2)) {
            Ok(line) => panic!("\n{why}, but the game also printed: {line}\n"),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {}
            Err(_) => panic!("\n{why}, so leave the loop with break.\n"),
        }
    }
}

/// Plays one game, and always picks the middle. Returns the secret, the tries, and the last line.
fn play() -> (u32, u32, String) {
    let mut game = Game::start();
    let (mut low, mut high) = (1, 100);
    for tries in 1..=7 {
        let guess = (low + high) / 2;
        let line = game.answer(&guess.to_string());
        match line.as_str() {
            "Too small" => low = guess + 1,
            "Too big" => high = guess - 1,
            win if win.starts_with("You win!") => {
                game.expect_the_end("The player has won");
                return (guess, tries, line);
            }
            other => panic!(
                "\nFor the guess {guess}, print  Too small,  Too big  or  You win!\nbut it printed:  {other}\n"
            ),
        }
        assert!(
            low <= high,
            "\nThese hints can't be right. The test typed {guess}, and the answer was: {line}\nLook at < and > in your match.\n"
        );
    }
    unreachable!("seven guesses are always enough")
}

/// The source code with every comment taken out, and no spaces or line breaks.
fn code() -> String {
    SOURCE
        .lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<String>()
        .split_whitespace()
        .collect()
}

#[test]
fn warm_up() {
    Game::start();
    assert!(
        code().contains("rand::random_range(1..=100)"),
        "\nKeep the secret random:  rand::random_range(1..=100)\n"
    );
}

#[test]
fn not_a_number() {
    let mut game = Game::start();
    for text in ["hello", "-5", "3.5"] {
        assert_eq!(
            game.answer(text),
            NUMBER,
            "\nThe test typed {text}. Use  let Ok(guess) = text.parse::<u32>() else {{ ... }};\n"
        );
    }
}

#[test]
fn only_1_to_100() {
    let mut game = Game::start();
    for text in ["0", "101", "500"] {
        assert_eq!(
            game.answer(text),
            RANGE,
            "\nThe test typed {text}. Check the guess before you compare it with the secret.\n"
        );
    }
    for text in ["1", "100"] {
        let line = game.answer(text);
        assert_ne!(line, RANGE, "\nThe guess {text} is allowed.\n");
        if line.starts_with("You win") {
            break;
        }
    }
}

#[test]
fn hints_and_a_winner() {
    let games: Vec<u32> = (0..8).map(|_| play().0).collect();
    assert!(
        games.iter().any(|secret| *secret != games[0]),
        "\nThe secret was {} in 8 games. It should be a new number every time.\n",
        games[0]
    );
}

#[test]
fn challenge_seven_tries() {
    // Always type 1. In the rare game where that's right, start again.
    let mut game = Game::start();
    let mut first = game.answer("1");
    for _ in 0..5 {
        if first.starts_with("You win") {
            game = Game::start();
            first = game.answer("1");
        }
    }
    assert_eq!(
        first, "Too small",
        "\nFirst finish task 3: when the guess is 1, the answer is  Too small\n"
    );
    for text in ["hello", "500", "1", "0", "1", "1", "1", "1"] {
        let want = match text {
            "hello" => NUMBER,
            "1" => "Too small",
            _ => RANGE,
        };
        assert_eq!(
            game.answer(text),
            want,
            "\nOnly guesses from 1 to 100 count as a try. The test typed {text}.\n"
        );
    }
    assert_eq!(
        game.answer("1"),
        "Too small",
        "\nThe seventh guess gets a hint too, before the game is over.\n"
    );
    let last = match game.screen.recv_timeout(Duration::from_secs(2)) {
        Ok(line) => line,
        Err(_) => panic!("\nAfter 7 wrong guesses, print  Game over! It was ...\n"),
    };
    let secret = last
        .strip_prefix("Game over! It was ")
        .and_then(|n| n.parse::<u32>().ok());
    assert!(
        secret.is_some_and(|n| (2..=100).contains(&n)),
        "\nAfter 7 wrong guesses, print  Game over! It was 37  (with the secret), but it printed:  {last}\n"
    );
    game.expect_the_end("The game is over");
}

#[test]
fn challenge_counts_the_tries() {
    for _ in 0..4 {
        let (_, tries, line) = play();
        assert_eq!(
            line,
            format!("You win! Tries: {tries}"),
            "\nCount every guess, the last one too.\n"
        );
    }
    assert!(
        !SOURCE.contains("psst"),
        "\nYour game works! Now delete the line that tells the secret:  println!(\"(psst: ...\n"
    );
}
