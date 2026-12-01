from pathlib import Path

import pytest
from aoe2rec_py.summary import RecSummary

REC = Path(__file__).parents[2] / "aoe2rec" / "beargwyn_vs_kamlesh.aoe2record"


def test_summary_players():
    with REC.open("rb") as handle:
        summary = RecSummary(handle)
    players = {
        number: (player["name"], player["elo"], player["resigned"])
        for number, player in summary.players.items()
    }
    assert players == {1: ("Beargwyn", 1153, True), 2: ("Kamlesh", 1113, False)}
    assert summary.get_duration().total_seconds() > 0
    assert summary.get_version()[1:3] == ("VER 9.4", 64.3)
    assert [p["civilization"] for p in summary.get_players()] == [21, 1]
    assert summary.get_settings()["speed"][0] == pytest.approx(1.69)
    assert summary.get_teams() == {frozenset({1}), frozenset({2})}
