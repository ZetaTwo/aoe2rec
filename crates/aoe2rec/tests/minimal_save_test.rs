use binrw::{BinRead, BinWrite};
use std::{io::Cursor, path::Path};

use aoe2rec::minimal::MinimalSave;

const REC: &str = "./beargwyn_vs_kamlesh.aoe2record";

fn player_names(save: &MinimalSave) -> Vec<String> {
    save.zheader
        .game_settings
        .players
        .iter()
        .map(|player| String::from(&player.name))
        .collect()
}

fn rewrite(save: &MinimalSave) -> MinimalSave {
    let mut output = Cursor::new(Vec::new());
    save.write(&mut output).unwrap();
    output.set_position(0);
    MinimalSave::read_le(&mut output).unwrap()
}

fn rename_players(save: &mut MinimalSave) {
    for (index, player) in (1..).zip(save.zheader.game_settings.players.iter_mut()) {
        player.name = (&format!("Player {index}")).into();
    }
}

#[test]
fn it_reads_minimal_save() {
    let result = MinimalSave::from_file(Path::new(REC)).unwrap();
    let game_version: String = result.zheader.game.clone().into();
    assert_eq!(game_version, "VER 9.4");
    assert_eq!(player_names(&result), ["Beargwyn", "Kamlesh"]);
}

#[test]
fn it_correctly_write_minimal_save() {
    let reparsed = rewrite(&MinimalSave::from_file(Path::new(REC)).unwrap());
    let game_version: String = reparsed.zheader.game.clone().into();
    assert_eq!(game_version, "VER 9.4");
    assert_eq!(player_names(&reparsed), ["Beargwyn", "Kamlesh"]);
}

#[test]
fn it_changes_the_names_of_the_players() {
    let mut result = MinimalSave::from_file(Path::new(REC)).unwrap();
    rename_players(&mut result);
    let reparsed = rewrite(&result);
    assert_eq!(player_names(&reparsed), ["Player 1", "Player 2"]);
}

#[test]
fn write_file() {
    let mut result = MinimalSave::from_file(Path::new(REC)).unwrap();
    rename_players(&mut result);
    let mut output = Cursor::new(Vec::new());
    result.write(&mut output).unwrap();
    assert!(!output.into_inner().is_empty());
}
