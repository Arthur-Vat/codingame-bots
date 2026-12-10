# Area bank pilot

The pilot of the area bank ([../areas.md](../areas.md)): 50 positions, 10 per area, and the owner's labels. This folder keeps them in the repository so that no label depends on a session's scratch files or on the review page alone.

| File | What it holds |
| --- | --- |
| `labels.jsonl` | The owner's labels, exported from the review page's database: one line per position (`id` is `<game>-<ply>-<area>`), with `verdict` (agree, disagree, unsure), `comment`, and for goal areas `cells` (`[x, y]` pairs) and `count`. `at` is the save time in milliseconds since 1970. |
| `positions.json` | The positions as the page shows them: the board from the mover's view, the teacher's key moves or 3-turn line, v041's plan and the move played. |
| `review-page.html` | The review page's source (an Artifact with a database collection `labels`). It also keeps every label in the browser and sends it again when the database is back. |
| `sample.py`, `spawn.py`, `build.py` | The scripts that drew the positions and built `positions.json`, from the data branch `claude/codingame-games` (commit 00267eafa) and the bank of v041's judged plies (`ice-and-fire-review codingame-judge ... --bank`). Seeds: 20261210 (areas), 20261212 (spawning units). |

The labels are exported again each time the owner reports a review round; the export replaces `labels.jsonl` and is never edited by hand.
