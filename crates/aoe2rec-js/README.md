# Age of Empires 2 Record parser

This is a WASM library to parse Age of Empires 2 DE save games

## Usage

Two functions take the rec's bytes (a `Uint8Array`); they throw when the rec does not
parse. The Python package (`aoe2rec-py`) has the same API.

- `parseRecSummary(data)`: a `MatchSummary` (settings, lobby, players with civ, team, Elo,
  resignation and eAPM, teams, chat), read without the full model. Fast.
- `parseRec(data)`: the whole rec as plain objects (every chapter header and operation).
  Large: about 30 times the rec.

```js
import { parseRecSummary } from "aoe2rec-js";

const input = document.getElementById("fileElem");
input.addEventListener("change", async () => {
  const file = input.files?.[0];
  if (!file) return;
  try {
    const summary = parseRecSummary(new Uint8Array(await file.arrayBuffer()));
    for (const player of summary.players) {
      console.log(player.name, player.civ, player.resign_time === undefined ? "won" : "lost");
    }
    console.log(JSON.stringify(summary)); // the classes have toJSON()
  } catch (error) {
    // Not every rec is guaranteed to parse.
    console.error("Failed to parse game", error);
  }
});
```
