use aoe2rec::summary::MatchSummary;
use aoe2rec::{Operation, Savegame};

fn player_names(savegame: &Savegame) -> Vec<String> {
    savegame
        .players()
        .iter()
        .map(|player| player.human_unsanitized_player_name.text().into_owned())
        .collect()
}

#[test]
fn it_parses_recs_with_multiple_chapters() {
    let path = std::path::PathBuf::from("Fallingstar_vs_Eden_multichapter.aoe2record");
    let savegame = Savegame::from_file(&path).unwrap();
    assert_eq!(player_names(&savegame), ["Fallingstar", "Eden"]);
    assert_eq!(savegame.header().save_version(), "67.2");
}

#[test]
fn it_parses_recs_with_version_64_3() {
    let path = std::path::PathBuf::from("beargwyn_vs_kamlesh.aoe2record");
    let savegame = Savegame::from_file(&path).unwrap();
    let header = savegame.header();
    assert_eq!(header.game(), "VER 9.4");
    assert_eq!((header.version_major(), header.version_minor()), (64, 3));
    assert_eq!(player_names(&savegame), ["Beargwyn", "Kamlesh"]);
    let civs: Vec<i32> = savegame
        .players()
        .iter()
        .map(|player| player.civilization_choice.specific_civilization_id)
        .collect();
    assert_eq!(civs, [21, 1]);
    let map = &header.world.base_world.map;
    assert_eq!((map.map_width, map.map_height), (120, 120));
}

#[test]
fn it_writes_renamed_players() {
    let mut savegame =
        Savegame::from_file(std::path::Path::new("beargwyn_vs_kamlesh.aoe2record")).unwrap();
    let options = &mut savegame.chapters[0]
        .header
        .file_header
        .game_options_read
        .game_options;
    for (index, player) in (1..).zip(options.player_info.iter_mut().take(2)) {
        player.human_unsanitized_player_name.bytes = format!("Player {index}").into_bytes();
    }
    let reparsed = Savegame::from_slice(&savegame.to_bytes().unwrap()).unwrap();
    assert_eq!(player_names(&reparsed), ["Player 1", "Player 2"]);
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
    let Some(Operation::PostGame(post_game)) = operations.iter().rev().nth(1) else {
        panic!("expected PostGame before the end of the replay");
    };
    let elos: Vec<(i32, i32)> = post_game.leaderboards[0]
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

#[test]
fn it_writes_edited_recs_only_when_consistent() {
    let data = std::fs::read("beargwyn_vs_kamlesh.aoe2record").unwrap();
    let mut savegame = Savegame::from_slice(&data).unwrap();
    let base_world = &mut savegame.chapters[0].header.world.base_world;
    // a count computed on write follows the list
    base_world.per_player[1].player_name = b"a longer player name".to_vec();
    let reparsed = Savegame::from_slice(&savegame.to_bytes().unwrap()).unwrap();
    assert_eq!(
        reparsed.chapters[0].header.world.base_world.per_player[1].player_name,
        b"a longer player name"
    );
    // a count that other lists share is checked instead
    let base_world = &mut savegame.chapters[0].header.world.base_world;
    let extra = base_world.victory_conditions[0].clone();
    base_world.victory_conditions.push(extra);
    assert!(savegame.to_bytes().is_err());
    // and so are the entries of a list against a count beside it
    let mut savegame = Savegame::from_slice(&data).unwrap();
    let row = &mut savegame.chapters[0].header.world.base_world.map.val.rows[0];
    let extra = row.tiles[0].clone();
    row.tiles.push(extra);
    assert!(savegame.to_bytes().is_err());
    // and so are the per-player lists deep inside the players, against `num_players`
    let mut savegame = Savegame::from_slice(&data).unwrap();
    let players = &mut savegame.chapters[0].header.world.base_world.players;
    let human = players
        .iter_mut()
        .find_map(|p| p.val.human_or_coop_player.as_mut())
        .unwrap();
    human.world_player_human_or_coop.base.relation.push(0);
    let error = savegame.to_bytes().unwrap_err().to_string();
    assert!(error.contains("relation.len() == num_players"), "{error}");
    // a field that the rec's version does not have cannot be written
    let mut savegame = Savegame::from_slice(&data).unwrap();
    let file_header = &mut savegame.chapters[0].header.file_header;
    assert!(file_header.unknown_67_1.is_none());
    file_header.unknown_67_1 = Some(Default::default());
    let error = savegame.to_bytes().unwrap_err().to_string();
    assert!(error.contains("unknown_67_1.is_some()"), "{error}");
}

#[test]
fn it_summarizes_without_the_full_model() {
    let data = std::fs::read("Fallingstar_vs_Eden_multichapter.aoe2record").unwrap();
    let summary = MatchSummary::from_slice(&data).unwrap();
    let savegame = Savegame::from_slice(&data).unwrap();
    assert_eq!(summary.chapters, 9);
    assert_eq!(summary.duration, savegame.get_duration());
    assert_eq!(summary.start_time, savegame.world_time());
    assert!(summary.completed);
    assert_eq!(
        (summary.diplomacy.as_str(), summary.team_sizes.as_str()),
        ("1v1", "1v1")
    );
    let players: Vec<_> = summary
        .players
        .iter()
        .map(|p| (p.name.as_str(), p.civ, p.elo, p.resign_time.is_some()))
        .collect();
    assert_eq!(
        players,
        [
            ("Fallingstar", 37, Some(1676), true),
            ("Eden", 53, Some(1667), false)
        ]
    );
    assert_eq!(summary.chat.len(), 34);
    assert_eq!(summary.chat[1].message, "gg wp");
    let winners: Vec<bool> = summary.teams.iter().map(|t| t.winner).collect();
    assert_eq!(winners, [false, true]);
}

#[test]
fn it_reports_the_error_rather_than_the_refused_rewind() {
    // binrw rewinds after a failed read; `NoSeek` refuses, and the parse error must still
    // be the one that happened. Cut inside the operations and inside the first header.
    let data = std::fs::read("beargwyn_vs_kamlesh.aoe2record").unwrap();
    for len in [data.len() / 2, 100] {
        let error = Savegame::from_slice(&data[..len])
            .err()
            .unwrap()
            .to_string();
        assert!(!error.contains("seek"), "{len}: {error}");
        assert!(!error.contains("rewinding"), "{len}: {error}");
    }
}

#[test]
fn it_reads_checkpoints_with_the_world_time_last() {
    let savegame =
        Savegame::from_file(std::path::Path::new("beargwyn_vs_kamlesh.aoe2record")).unwrap();
    let mut time = 0;
    let mut checkpoints = 0;
    for operation in savegame.operations() {
        match operation {
            Operation::Sync { time_increment } => time += time_increment,
            Operation::Checkpoint { world_time, .. } => {
                assert_eq!(*world_time, time);
                checkpoints += 1;
            }
            _ => {}
        }
    }
    assert!(checkpoints > 0);
}

#[test]
fn operations_stay_small() {
    // Nearly every operation is a sync or a viewlock; the large variants are boxed so they
    // don't size every element of a game's 400k operations (360 bytes each unboxed).
    assert!(std::mem::size_of::<Operation>() <= 16);
}

/// A truncated operation fails before reading anything, so binrw rewinds and tries the other
/// arms. With `verbose-errors` the error lists each arm's failure (the truncated field
/// included); without it (binrw's `return_unexpected_error`, a fifth of the full parse) only
/// the position.
#[test]
fn truncated_operations_report_arms_only_with_verbose_errors() {
    use binrw::{io::NoSeek, BinRead, Endian};
    let sync = [1u8; 3];
    let err = Operation::read_options(&mut NoSeek::new(&sync[..]), Endian::Little, (2, 0, false))
        .unwrap_err();
    if cfg!(feature = "verbose-errors") {
        assert!(matches!(err, binrw::Error::EnumErrors { .. }), "{err:?}");
    } else {
        assert!(
            matches!(err, binrw::Error::NoVariantMatch { .. }),
            "{err:?}"
        );
    }
}
