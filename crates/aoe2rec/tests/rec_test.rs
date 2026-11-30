use aoe2rec::{Operation, Savegame};

#[test]
fn it_parses_recs_with_multiple_chapters() {
    let path = std::path::PathBuf::from("Fallingstar_vs_Eden_multichapter.aoe2record");
    let savegame = Savegame::from_file(&path).unwrap();
    let player1: String = savegame.chapters[0].zheader.game_settings.players[0]
        .name
        .clone()
        .into();
    assert_eq!(player1, "Fallingstar");
}

#[test]
fn it_parses_recs_with_version_64_3() {
    let path = std::path::PathBuf::from("beargwyn_vs_kamlesh.aoe2record");
    let savegame = Savegame::from_file(&path).unwrap();
    assert_eq!(64u16, savegame.chapters[0].zheader.version_major);
    assert_eq!(3u16, savegame.chapters[0].zheader.version_minor);
    let player1 = &savegame.chapters[0].zheader.game_settings.players[0];
    assert_eq!(String::from(player1.name.clone()), "Beargwyn");
}

#[test]
fn it_sums_duration_across_all_chapters() {
    let path = std::path::PathBuf::from("Fallingstar_vs_Eden_multichapter.aoe2record");
    let savegame = Savegame::from_file(&path).unwrap();
    assert_eq!(savegame.chapters.len(), 9);
    assert_eq!(savegame.get_duration(), 2692367);
}

#[test]
fn it_parses_postgame_and_end_of_replay() {
    let path = std::path::PathBuf::from("beargwyn_vs_kamlesh.aoe2record");
    let savegame = Savegame::from_file(&path).unwrap();
    let operations: Vec<_> = savegame.operations().collect();
    assert!(matches!(operations.last(), Some(Operation::EndOfReplay)));
    let Some(Operation::PostGame { leaderboards, .. }) = operations.iter().rev().nth(1) else {
        panic!("expected PostGame before the end of the replay");
    };
    let elos: Vec<(i32, i32)> = leaderboards[0]
        .players
        .iter()
        .map(|p| (p.player_number, p.elo))
        .collect();
    assert_eq!(elos, [(1, 1113), (0, 1153)]);
}
