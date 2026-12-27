#[path = "../src/game.rs"]
mod game;

use game::Game;
use std::process::{Command, Stdio};

#[test]
fn rejects_non_terminal_input_without_escape_sequences() {
    let output = Command::new(env!("CARGO_BIN_EXE_terminal-pokemon"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("terminal"));
}

fn encounter(game: &mut Game) {
    game.x = 27;
    game.y = 2;
    game.move_by(1, 0);
    assert_eq!(game.wild_hp, 2);
}

#[test]
fn attack_retaliates_and_weakened_capture_joins_party() {
    let mut game = Game::new();
    encounter(&mut game);
    game.enter();
    assert_eq!((game.hp, game.wild_hp), (4, 1));
    game.move_by(1, 0);
    game.enter();
    assert_eq!((game.balls, game.wild_hp), (2, 0));
    assert_eq!(game.party, ["Pikachu", "Pidgey"]);
    game.toggle_party();
    assert!(game.party_open);
    game.enter();
    assert!(!game.party_open);
}

#[test]
fn balls_are_finite_fainting_retains_them_and_healer_replenishes() {
    let mut game = Game::new();
    encounter(&mut game);
    game.move_by(1, 0);
    for _ in 0..4 {
        game.enter();
    }
    assert_eq!((game.balls, game.wild_hp), (0, 2));
    assert!(game.message.contains("No Poké Balls"));
    game.hp = 1;
    game.move_by(-1, 0);
    game.enter();
    assert_eq!((game.hp, game.balls, game.wild_hp), (5, 0, 0));
    assert_eq!((game.x, game.y), (8, 7));
    game.x = 12;
    game.y = 4;
    game.enter();
    assert_eq!((game.hp, game.balls), (5, 3));
}

#[test]
fn defeat_and_flee_end_encounters() {
    let mut game = Game::new();
    encounter(&mut game);
    game.enter();
    game.enter();
    assert_eq!((game.wild_hp, game.hp), (0, 4));
    encounter(&mut game);
    game.move_by(-1, 0);
    game.enter();
    assert_eq!(game.wild_hp, 0);
}
