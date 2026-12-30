---
id: E227
date: 2026-12-30
pull_request: "none yet"
parent: ice-and-fire-v055
hypothesis: "A faster search, and networks trained on the released bot's own games, beat `ice-and-fire-v055`."
short: "A search a fifth faster, and networks trained on the released bot's own games, beat `ice-and-fire-v055`"
change: "The networks read each cell whole, by its kind, with whole numbers up to the last layer; their weights come from games of the released bot."
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
screening: pending
decision: pending
cg_rank: not reported
---

The goal, set by the owner on 2026-12-30: +80 Elo over v055 at a judgement of 8,000 pairs (ADR 0073), several improvements stacked, then the SPRT and the submission.

*Read below in order of time:* each section says what was known then.

## v055's games on CodinGame

171 games of its ranking (submission 42128525), judged by a faster build of its own search: 19% lost, large misses 5.5% (v054: 4.5%), foreseen large removals 4.1% (3.8%), 4 HQ threats not foreseen (2). By opponent, won and lost: zasmu 32–3, testing_llm 27–3, ArturBieniek 21–7, tarriel 17–11, Miek93 16–8, Yizhi1026 8–0.

## A faster search

40% more time for the whole turn was worth +42 Elo in E226, so speed is the surest gain left. A profile of v055 gave a third of the time to the networks and the correction, and another tenth to finding what changed since the last position.

- **Whole numbers up to the last layer:** the second layer's weights are multiples of 1/64 and the units' values of 1/128, so that SSE2 multiplies and adds eight at a time.
- **Cells read whole:** a network used to add a row of weights for each fact true of a cell (whose land, which unit, who reaches it). All of a cell's facts now make one number, its kind, and the row of a kind in a cell is made once, the first time the search meets it: a change costs one subtraction and one addition instead of three or four of each. The correction does the same.
- **Aligned rows,** so that SSE2 adds them straight from memory, and one reading of the cells for both networks.
- **The last search of the short games keeps time** (E226's known limit): its answers are tried in the other games only while the turn lasts.

By counts of instructions and misses (cachegrind, 4 positions): 1.22 times as fast as v055. By the Speed workflow (run 52832786708), before the last step: 600 tries take 0.826 [0.821, 0.828] of v055's time, or 1.21 times as fast.

**What gained nothing:** another order of the tries (3% at most), weights laid out by cell first, finding the changed cells without branches, starting from the nearest of several kept positions, leaving the correction out when the score is settled, and computing the reach of the units that move only.

## Settings that cost time, on the faster bot

Tried before without gain, they may pay now that a try costs less. 92,918 games between settings drawn at random, equal time (run 52835754072, branch `claude/ice-and-fire-e227-study`, commit 0d4beb2, seed 4448; ± 3.2 with two values, 3.9 with three):

| Setting | Bot | Tried | Elo over it |
|---|---|---|---|
| Plans that the short games compare | 3 | 4 | **+9.1** |
| Rounds of these games at most | 2 | 3 | -0.4 |
| Share of the turn for them, % | 32 | 38 | -3.0 |
| Margin of the small network's guesses within them, % | 100 | 65, 40 | -2.2, -1.0 |
| The same elsewhere | 100 | 65 | -1.2 |
| The correction left out within them | no | yes | **-17.9** |
| Replies that their searches remember | 20 | 10 | -2.7 |
| Time of the first search of a round, the opponent's, % of an even share | 100 | 150, 200 | **+5.3**, +3.4 |
| The same for ours | 100 | 150 | +1.3 |
| Parts of the formula left out after turn 8: the relief for units that can be killed; the units that are stuck; both, and the walls | none | each of the three | +5.8, +4.3, **+5.5** (± 4.5) |

A fourth plan gave -0.5 ± 3.8 in E226, at v055's speed. The first search of a side finds what the others start from, so more time there serves them all. What the formula says of killable and stuck units and of walls, the networks know after turn 8.
