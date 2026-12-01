import collections
import json
from collections import defaultdict
from dataclasses import dataclass
from datetime import datetime, timedelta
from typing import IO, Literal, TypeAlias, TypedDict

try:
    from typing import override
except ImportError:

    def override(f):
        return f


from aoe2rec_py import parse_rec_summary

DiplomacyTypes: TypeAlias = Literal["1v1", "TG", "FFA", "Other"]


class Diplomacy(TypedDict):
    team_size: str
    type: DiplomacyTypes


@dataclass
class Chat:
    timestamp: timedelta
    player: str
    message: str

    @override
    def __str__(self):
        return f"{self.timestamp} - {self.player}: {self.message}"


def _player(info):
    """A lobby player (`PlayerInfo`) under the names this summary uses."""
    return {
        "name": info["human_unsanitized_player_name"],
        "civ_id": info["civilization_choice"]["specific_civilization_id"],
        # genie: scenario_player_index; the player's color in the corpus.
        "color_id": info["scenario_player_index"],
        "resolved_team_id": info["resolved_team"],
        "player_type": info["humanity"],
        "profile_id": info["rl_profile_id"],
        "prefer_random": bool(info["prefers_random_civs"]),
    }


class RecSummary:
    chats: list[Chat]

    def __init__(self, handle: IO[bytes]):
        data = handle.read()
        self._cache = parse_rec_summary(data)
        self.players = {
            player_id + 1: {"resigned": False, "elo": 0, "eapm": 0, **_player(info)}
            for player_id, info in enumerate(self._cache["players"])
        }
        self.duration: float = 0
        self.chats: list[Chat] = []

        self._parse_operations()

    def _get_operations(self):
        yield from self._cache["operations"]

    def _parse_operations(self):
        eapm_counter = collections.Counter()
        for event in self._get_operations():
            if "Sync" in event:
                self.duration += event["Sync"]["time_increment"]
            if "Chat" in event:
                chat = json.loads(event["Chat"]["text"])
                self.chats.append(
                    Chat(
                        self.get_duration(),
                        self.players[chat["player"]]["name"],
                        chat["message"],
                    )
                )
            if "Action" in event:
                for command_type, command in event["Action"]["command"].items():
                    eapm_counter[command["commp_id"]] += 1
                    if command_type == "Resign":
                        self.players[command["commp_id"]]["resigned"] = True
            if "PostGame" in event and event["PostGame"]["leaderboards"]:
                for player in event["PostGame"]["leaderboards"][0]["players"]:
                    if (player["player_number"] + 1) in self.players:
                        self.players[player["player_number"] + 1]["elo"] = player["elo"]
        total_minutes = self.get_duration().total_seconds() / 60
        for player_id, action_count in eapm_counter.items():
            self.players[player_id]["eapm"] = round(action_count / total_minutes)

    def get_chat(self) -> list[Chat]:
        return self.chats

    def get_postgame(self):
        return None

    def has_achievements(self):
        return False

    def get_header(self):
        return self._cache["header"]

    def get_start_time(self):
        return self.get_header()["replay"]["world_time"]

    def get_duration(self):
        return timedelta(milliseconds=self.duration + self.get_start_time())

    def get_restored(self):
        return self.get_start_time() > 0, self.get_start_time()

    def get_version(self):
        header = self.get_header()
        major = header["version_major"]
        minor = header["version_minor"]
        version = float(f"{major}.{minor}")
        return (
            "DE",
            header["game"],
            version,
            -1,
            header["build"],
        )

    def get_owner(self):
        return self.get_header()["replay"]["local_player_index"]

    def get_teams(self) -> set[frozenset[int]]:
        teams: defaultdict[int, list[int]] = defaultdict(list)
        for player_id, player in self.players.items():
            team_id: int = player["resolved_team_id"]
            if team_id > 1:
                teams[team_id].append(player_id)
            elif team_id == 1:
                teams[player_id + 8].append(player_id)
        return {frozenset(s) for s in teams.values()}

    def get_diplomacy(self) -> Diplomacy:
        diplo_type = self._get_diplomacy_type()
        if diplo_type == "FFA":
            return {"type": diplo_type, "team_size": "FFA"}
        team_sizes = [str(len(team)) for team in self.get_teams()]
        return {"type": diplo_type, "team_size": "v".join(team_sizes)}

    def get_players(self):
        return [
            {
                "name": player["name"],
                "number": player_id,
                "civilization": player["civ_id"],
                "color_id": player["color_id"],
                "human": player["player_type"] == 2,
                "winner": not player["resigned"],
                "user_id": player["profile_id"],
                "position": [
                    None,
                    None,
                ],  # TODO: Parse players objects and find starting TC
                "rate_snapshot": player["elo"],
                "prefer_random": player["prefer_random"],
                "eapm": player["eapm"],
            }
            for player_id, player in self.players.items()
        ]

    def get_objects(self):
        raise NotImplementedError()

    def get_platform(self):
        settings = self.get_header()["game_options"]
        guid = settings["game_id"]
        guid_str = f"{guid[0]:02x}{guid[1]:02x}{guid[2]:02x}{guid[3]:02x}-{guid[4]:02x}{guid[5]:02x}-{guid[6]:02x}{guid[7]:02x}-{guid[8]:02x}{guid[9]:02x}-{guid[10]:02x}{guid[11]:02x}{guid[12]:02x}{guid[13]:02x}{guid[14]:02x}{guid[15]:02x}"
        return {
            "platform_id": "de",
            "platform_match_id": guid_str,
            "rated": bool(settings["is_ranked"]),
            "lobby_name": settings["game_title"],
            "spec_delay": settings["spectator_delay"],
            "allow_specs": bool(settings["allow_spectators"]),
            "private": settings["lobby_visibility"] == 2,
        }

    def _get_diplomacy_type(self) -> DiplomacyTypes:
        n_teams = len(self.get_teams())
        n_players = len(self.players)
        if n_teams == 2 and n_players > 2:
            return "TG"
        if n_players == 2:
            return "1v1"
        if n_teams == n_players or (n_teams == 1 and n_players > 2):
            return "FFA"
        return "Other"

    def get_settings(self):
        settings = self.get_header()["game_options"]
        # TODO: Add missing names from constants in aocref
        return {
            "type": (settings["game_mode"], "<Missing>"),
            "difficulty": (settings["difficulty"], "<Missing>"),
            "population_limit": settings["population_limit"],
            "speed": (settings["game_speed"], "<Missing>"),
            "cheats": bool(settings["cheats_enabled"]),
            "team_together": bool(settings["team_positions"]),
            "all_technologies": bool(settings["full_tech_tree_enabled"]),
            "lock_speed": bool(settings["speed_locked"]),
            "lock_teams": bool(settings["teams_locked"]),
            "map_reveal_choice": (settings["visibility_kind"], "<Missing>"),
            "diplomacy_type": self._get_diplomacy_type(),
            "starting_resouces": (settings["resource_level"], "<Missing>"),
            "starting_age": (settings["starting_age"], "<Missing>"),
            "ending_age": (settings["ending_age"], "<Missing>"),
            "victory_condition": (settings["victory_get_kind"], "<Missing>"),
            "treaty_length": settings["treaty_length"],
            "multiqueue": True,  # Always true for DE
            "hidden_civs": bool(settings["hide_civ_names"]),
        }

    def get_file_hash(self):
        raise NotImplementedError()

    def get_hash(self):
        raise NotImplementedError()

    def get_encoding(self):
        raise NotImplementedError()

    def get_language(self):
        raise NotImplementedError()

    def get_device(self):
        raise NotImplementedError()

    def get_map(self):
        raise NotImplementedError()

    def get_dataset(self):
        raise NotImplementedError()

    def get_completed(self):
        raise NotImplementedError()

    def get_mirror(self):
        raise NotImplementedError()

    def get_played(self):
        return datetime.fromtimestamp(self.get_header()["timestamp"])


class NotImplementedError(Exception):
    pass


def test():
    with open("ClickBait_vs_Numerfolt_G1b.aoe2record", "rb") as f:
        return RecSummary(f)
