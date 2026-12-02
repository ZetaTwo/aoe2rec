/// The names the world players save their civilization by from 67, by the game's id (the
/// game options' `specific_civilization_id`). Every pair in the corpus (2026-12-02).
const CIV_NAMES: &[(i32, &str)] = &[
    (1, "BRITON-CIV"),
    (2, "FRANKISH-CIV"),
    (3, "GOTHIC-CIV"),
    (4, "TEUTONIC-CIV"),
    (5, "JAPANESE-CIV"),
    (6, "CHINESE-CIV"),
    (7, "BYZANTINE-CIV"),
    (8, "PERSIAN-CIV"),
    (9, "SARACEN-CIV"),
    (10, "TURKISH-CIV"),
    (11, "VIKING-CIV"),
    (12, "MONGOL-CIV"),
    (13, "CELTIC-CIV"),
    (14, "SPANISH-CIV"),
    (15, "AZTEC-CIV"),
    (16, "MAYAN-CIV"),
    (17, "HUN-CIV"),
    (18, "KOREAN-CIV"),
    (19, "ITALIAN-CIV"),
    (20, "INDIAN-CIV"),
    (21, "INCAN-CIV"),
    (22, "MAGYAR-CIV"),
    (23, "SLAVIC-CIV"),
    (24, "PORTUGUESE-CIV"),
    (25, "ETHIOPIAN-CIV"),
    (26, "MALIAN-CIV"),
    (27, "BERBERS-CIV"),
    (28, "KHMER-CIV"),
    (29, "MALAY-CIV"),
    (30, "BURMESE-CIV"),
    (31, "VIETNAMESE-CIV"),
    (32, "BULGARIANS-CIV"),
    (33, "TATARS-CIV"),
    (34, "CUMANS-CIV"),
    (35, "LITHUANIANS-CIV"),
    (36, "BURGUNDIANS-CIV"),
    (37, "SICILIANS-CIV"),
    (38, "POLES-CIV"),
    (39, "BOHEMIANS-CIV"),
    (40, "DRAVIDIANS-CIV"),
    (41, "BENGALIS-CIV"),
    (42, "GURJARAS-CIV"),
    (43, "ROMANS-CIV"),
    (44, "ARMENIANS-CIV"),
    (45, "GEORGIANS-CIV"),
    (49, "SHU-CIV"),
    (50, "WU-CIV"),
    (51, "WEI-CIV"),
    (52, "JURCHENS-CIV"),
    (53, "KHITANS-CIV"),
    (57, "MUISCA-CIV"),
    (58, "MAPUCHE-CIV"),
    (59, "TUPI-CIV"),
    (60, "SAXONS-CIV"),
    (61, "VARANGIANS-CIV"),
    (62, "DANES-CIV"),
];

/// The name a world player saves a civilization by (from 67), if known.
pub fn civ_name(civ: i32) -> Option<&'static str> {
    CIV_NAMES
        .iter()
        .find(|(id, _)| *id == civ)
        .map(|(_, name)| *name)
}

/// The civilizations with a known name, by id.
pub fn known_civs() -> impl Iterator<Item = i32> {
    CIV_NAMES.iter().map(|(id, _)| *id)
}
