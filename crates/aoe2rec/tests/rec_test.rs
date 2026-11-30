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

/// The operation bytes of each chapter, located by the file's own offsets.
fn operation_sections<'a>(data: &'a [u8], savegame: &Savegame) -> Vec<&'a [u8]> {
    savegame
        .chapters
        .iter()
        .map(|chapter| {
            let end = match chapter.next_chapter_address {
                0 => data.len(),
                next => next as usize,
            };
            &data[chapter.header_end as usize..end]
        })
        .collect()
}

#[test]
fn it_writes_recs_back() {
    for name in [
        "beargwyn_vs_kamlesh.aoe2record",
        "Fallingstar_vs_Eden_multichapter.aoe2record",
    ] {
        let data = std::fs::read(name).unwrap();
        let savegame = Savegame::from_slice(&data).unwrap();
        let rewritten = savegame.to_bytes().unwrap();
        let reparsed = Savegame::from_slice(&rewritten).unwrap();
        assert_eq!(
            operation_sections(&data, &savegame),
            operation_sections(&rewritten, &reparsed),
            "{name}"
        );
        assert_eq!(reparsed.to_bytes().unwrap(), rewritten, "{name}");
    }
}
