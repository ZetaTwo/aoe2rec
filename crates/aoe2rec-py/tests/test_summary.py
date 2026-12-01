from pathlib import Path

import pytest
from aoe2rec_py import MatchSummary, parse_rec, parse_rec_summary

RECS = Path(__file__).parents[2] / "aoe2rec"
REC = RECS / "beargwyn_vs_kamlesh.aoe2record"
MULTICHAPTER = RECS / "Fallingstar_vs_Eden_multichapter.aoe2record"


def test_match_summary():
    summary = parse_rec_summary(REC.read_bytes())
    assert isinstance(summary, MatchSummary)
    assert (summary.game, summary.version_major, summary.version_minor) == (
        "VER 9.4",
        64,
        3,
    )
    players = [
        (p.name, p.civ, p.elo, p.resign_time is not None) for p in summary.players
    ]
    assert players == [("Beargwyn", 21, 1153, True), ("Kamlesh", 1, 1113, False)]
    assert summary.settings.speed == pytest.approx(1.69)
    assert [team.winner for team in summary.teams] == [False, True]
    assert summary.to_dict()["players"][0]["name"] == "Beargwyn"
    assert "Beargwyn" in repr(summary.players[0])


def test_match_summary_multichapter():
    summary = parse_rec_summary(MULTICHAPTER.read_bytes())
    assert summary.chapters == 9
    assert summary.completed
    assert summary.chat[1].message == "gg wp"


def test_full_model():
    rec = parse_rec(REC.read_bytes())
    options = rec["chapters"][0]["header"]["file_header"]["game_options_read"]
    names = [
        p["human_unsanitized_player_name"]
        for p in options["game_options"]["player_info"]
    ]
    assert names[:2] == ["Beargwyn", "Kamlesh"]


def test_invalid_rec():
    with pytest.raises(ValueError):
        parse_rec_summary(b"not a rec")
