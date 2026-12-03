use aoe2rec::summary::MatchSummary;
use aoe2rec::{Operation, PostGameOperation, Savegame};
use aoe2rec_edit::{
    civ_name, operations_size, remove_chat, resize_operations, set_civ, set_lobby_ids, set_map,
    set_played_at, set_random_map_seed, Error, Map, Rng,
};

/// 64.3, one chapter: civilizations saved by id.
const ONE_CHAPTER: &str = "../aoe2rec/beargwyn_vs_kamlesh.aoe2record";
/// 67.2, nine chapters: civilizations saved by name.
const NINE_CHAPTERS: &str = "../aoe2rec/Fallingstar_vs_Eden_multichapter.aoe2record";

fn load(path: &str) -> Savegame {
    Savegame::from_file(std::path::Path::new(path)).unwrap()
}

/// Writes the rec, reads it back with both parsers and checks it writes back the same.
fn rewrite(save: &Savegame) -> (Vec<u8>, Savegame, MatchSummary) {
    let data = save.to_bytes().unwrap();
    let reparsed = Savegame::from_slice(&data).unwrap();
    assert_eq!(reparsed.to_bytes().unwrap(), data);
    let summary = MatchSummary::from_slice(&data).unwrap();
    (data, reparsed, summary)
}

fn world_civ(save: &Savegame, chapter: usize, player: usize) -> (Option<String>, Option<u8>) {
    let p = &save.chapters[chapter].header.world.base_world.players[player].val;
    let base = &p
        .human_or_coop_player
        .as_ref()
        .unwrap()
        .world_player_human_or_coop
        .base;
    (
        base.civ_name.as_ref().map(|name| name.text().into_owned()),
        base.civ_id,
    )
}

#[test]
fn it_sets_civs_by_id_and_by_name() {
    let mut save = load(ONE_CHAPTER);
    set_civ(&mut save, 1, 19).unwrap();
    set_civ(&mut save, 2, 40).unwrap();
    let (_, reparsed, summary) = rewrite(&save);
    let civs: Vec<i32> = summary.players.iter().map(|p| p.civ).collect();
    assert_eq!(civs, [19, 40]);
    assert_eq!(world_civ(&reparsed, 0, 1), (None, Some(19)));

    let mut save = load(NINE_CHAPTERS);
    set_civ(&mut save, 1, 53).unwrap();
    let (_, reparsed, summary) = rewrite(&save);
    assert_eq!(summary.players[0].civ, 53);
    for chapter in 0..reparsed.chapters.len() {
        assert_eq!(
            world_civ(&reparsed, chapter, 1),
            (Some("KHITANS-CIV".to_string()), None)
        );
    }

    assert_eq!(set_civ(&mut save, 1, 54), Err(Error::UnknownCiv(54)));
    assert_eq!(set_civ(&mut save, 7, 1), Err(Error::NoSuchPlayer(7)));
    assert_eq!(civ_name(1), Some("BRITON-CIV"));
}

#[test]
fn it_sets_the_map_time_and_lobby() {
    let mut save = load(NINE_CHAPTERS);
    let file = "SUBSCRIBEDMODS:RANDOM_MAPS:Valley.rms:445905_Maps:false";
    set_map(&mut save, &Map::Custom(file.to_string()));
    set_random_map_seed(&mut save, 1234);
    set_played_at(&mut save, 1_750_000_000);
    set_lobby_ids(&mut save, [1; 16], [2; 16]);
    let (_, _, summary) = rewrite(&save);
    assert_eq!(
        (summary.settings.selected_map, summary.settings.resolved_map),
        (59, 59)
    );
    assert_eq!(summary.settings.random_map_file, file);
    assert_eq!(summary.settings.random_map_seed, 1234);
    assert_eq!(summary.played_at, 1_750_000_000);
    let before = MatchSummary::from_slice(&load(NINE_CHAPTERS).to_bytes().unwrap()).unwrap();
    assert_ne!(summary.lobby.game_id, before.lobby.game_id);
    assert_ne!(summary.lobby.game_session_id, before.lobby.game_session_id);

    set_map(&mut save, &Map::Builtin(9));
    let (_, _, summary) = rewrite(&save);
    assert_eq!(
        (summary.settings.selected_map, summary.settings.resolved_map),
        (9, 9)
    );
    assert_eq!(summary.settings.random_map_file, "NONE:NONE:::false");
}

#[test]
fn it_removes_the_chat() {
    let mut save = load(NINE_CHAPTERS);
    assert_eq!(remove_chat(&mut save), 34);
    let (_, _, summary) = rewrite(&save);
    assert!(summary.chat.is_empty());
}

/// The checkpoints and actions are at the time the syncs before them add up to, and so is
/// the post-game game length.
fn assert_timed(save: &Savegame) {
    let mut time = 0;
    let mut checkpoints = 0;
    let mut since_checkpoint = 0;
    for operation in save.operations() {
        match operation {
            Operation::Sync { time_increment } => {
                time += time_increment;
                since_checkpoint += 1;
            }
            Operation::Checkpoint { world_time, .. } => {
                assert_eq!(*world_time, time);
                if checkpoints > 0 {
                    assert_eq!(since_checkpoint, 500);
                }
                checkpoints += 1;
                since_checkpoint = 0;
            }
            Operation::Action { world_time, .. } => assert_eq!(*world_time, time),
            Operation::PostGame(PostGameOperation { game_length, .. }) => {
                assert_eq!(*game_length, time)
            }
            _ => {}
        }
    }
    assert!(checkpoints > 2);
}

#[test]
fn it_resizes_the_operations() {
    let original = load(ONE_CHAPTER);
    let size = operations_size(&original).unwrap();
    let file_size = original.to_bytes().unwrap().len() as u64;
    let duration = original.get_duration();
    for (target, seed) in [(size / 2, 1), (size * 2, 2), (size * 3 / 2, 3)] {
        let mut save = load(ONE_CHAPTER);
        let resized = resize_operations(&mut save, target, &mut Rng::new(seed)).unwrap();
        let (data, reparsed, summary) = rewrite(&save);
        assert_eq!(operations_size(&reparsed).unwrap(), resized);
        assert_eq!(data.len() as u64, file_size - size + resized);
        // within one stretch of 500 ticks (well under 5% of these operations)
        assert!(resized.abs_diff(target) < size / 20, "{target}: {resized}");
        assert_timed(&reparsed);
        assert_eq!(summary.duration, reparsed.get_duration());
        assert_ne!(summary.duration, duration);
        // the resignation and the post-game block are still there
        assert!(summary.completed);
        assert!(summary.players.iter().any(|p| p.resign_time.is_some()));
    }

    let mut save = load(ONE_CHAPTER);
    let first = resize_operations(&mut save, size / 2, &mut Rng::new(7)).unwrap();
    let mut again = load(ONE_CHAPTER);
    assert_eq!(
        resize_operations(&mut again, size / 2, &mut Rng::new(7)).unwrap(),
        first
    );
    assert_eq!(save.to_bytes().unwrap(), again.to_bytes().unwrap());

    let mut save = load(NINE_CHAPTERS);
    assert_eq!(
        resize_operations(&mut save, size, &mut Rng::new(1)),
        Err(Error::MultipleChapters(9))
    );
    let mut save = load(ONE_CHAPTER);
    assert!(matches!(
        resize_operations(&mut save, size * 100, &mut Rng::new(1)),
        Err(Error::TargetOutOfRange { .. })
    ));
}
