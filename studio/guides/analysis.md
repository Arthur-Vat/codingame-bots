# The analysis program

The protocol between the studio and a game's analysis program.

Each game has at most one, `games/<game>/analysis` ([ADR 0032](../../docs/adr/0032-analysis-engine.md)): a library with a small command, built from the current code with the settings of the latest release (a test fails when they differ). Ultimate Tic-Tac-Toe's is `uttt-analysis` ([guide](../../games/uttt/guides/analysis.md)).

- The command reads all of stdin, writes the answer on stdout (flushed line by line), and exits 0 after a report or an error line.
- The library is `analyse(request, emit)`: `emit` gets each line without its newline, and nothing follows a line for which it returns false. `analyse_with_stop(request, emit, stop)` also asks `stop` before each step of at most 1000 iterations and ends with no further line when it says true.
- The browser runs it as WebAssembly; the local server links it and runs it natively on a thread (see [Analyses](server.md#analyses)).

A request is one JSON object:

```json
{
  "moves": ["4 4", "4 3"],
  "iterations": 1000000,
  "report_every": 20000,
  "depth": 10,
  "seed": "1"
}
```

| Field | Default | Range | Meaning |
| --- | --- | --- | --- |
| `moves` | required | at most 200 entries | the turns from the start, openings included, each the player's answer (lines joined by "\n"; "row col" for Ultimate Tic-Tac-Toe) |
| `iterations` | 1000000 | 1 to 100000000 | the search stops after this many |
| `report_every` | 20000 | 1000 to 10000000 | a report after every this many |
| `depth` | 10 | 1 to 40 | the longest line reported |
| `seed` | "1" | unsigned 64-bit, as a decimal string | the search's seed |

Any other field, a missing `moves`, a wrong type or a value out of range is an error.

The answer is JSON lines, one object a line. A report:

```json
{
  "report": {
    "iterations": 20000,
    "nodes": 35210,
    "to_move": 0,
    "proven": null,
    "wdl": [0.4512, 0.1003, 0.4485],
    "moves": [
      {
        "move": "4 4",
        "visits": 5012,
        "wdl": [0.4512, 0.1003, 0.4485],
        "proven": null,
        "line": ["4 4", "4 3", "3 1"]
      }
    ],
    "done": false,
    "stop": null
  }
}
```

- `iterations`: run so far for this request. `nodes`: the tree's nodes.
- `to_move`: 0 (X, who moves first) or 1 (O); `null` when the game is over.
- `proven`: the seat proven to win, or `null`.
- `wdl`: `[seat 0 wins, draw, seat 1 wins]`, from 0 to 1, rounded to 4 decimals, adding up to 1 in ten-thousandths (as floats the sum may differ, so a UI must not test equality). The position's are those of the first move.
- `moves`: every legal move, the one the search would play first, then by visits. Each has `move` (the answer text), `visits`, `proven`, `line` (the move, then the most visited answer at each ply, at most `depth` moves) and `wdl`, which is `null` for an untried move (`visits` 0, when `iterations` is below the number of moves; its `line` is just the move).
- `done` is true on the last report only, where `stop` says why: `"iterations"`, `"proven"`, `"nodes"` (the node limit) or `"over"` (the game is over: the only report, with `iterations` 0, `nodes` 0, no moves, and `wdl` the result, such as `[1,0,0]`). `stop` is `null` before.
- An error is one line `{"error": "message"}` and nothing else, such as `move 3 ("9 9") is not legal`.

The same request gives the same lines (the search is seeded and counts iterations, not time).

Implementation notes, not promised by the protocol:

- Error messages number moves from 1. A move after the game is over is an error.
- Ultimate Tic-Tac-Toe's node limit is 8,000,000 (320 MB of nodes; stays under the 2^23 nodes at which the tree's vector would double to 671 MB). The tree's size is checked every 1000 iterations at most, so a large `report_every` cannot fill the memory.
- A move's `wdl` comes from its average score and share of draws (`cg-search`'s `analysis` feature, which bots never enable). Since `uttt-v011` only finished games give a draw of exactly ½, so the draw share is 0 until the search reaches the end of the game. A proven move is exactly `[1,0,0]` or `[0,0,1]`. In a finished game's report `proven` is `null`.
