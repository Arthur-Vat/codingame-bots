---
id: E192
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v044
hypothesis: Around E189's candidate `loi`, some of the constants that no screening design has moved yet (mines early in the game, the opening's end and its first-turn score, the tactics' search bounds, a few generator and evaluation switches) have better values, and a screening design over 15 of them at once finds which way each should move.
change: None in the bot by itself; 32 design runs, each a commit of the branch with the 15 constants at their low or high level, from E189's candidate `loi` (`ice-and-fire-v045`).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---

## Why

The designs E188 and E190 found steps worth about 50 Elo together over `ice-and-fire-v044`
(E189), on constants that had each been set once, by a screening of one at a time, long
before the bot around them changed. Other constants of the same kind were left out of those
designs. Around `loi` some of them may also sit away from their best, and a design of 32 runs
measures 15 main effects at once, clear of the two-factor interactions (resolution IV).

## Change

On the branch `claude/ice-and-fire-e192-loi-design`, from E189's candidate. The design is the
16-run Sylvester Hadamard matrix (columns 1 to 15) and its fold-over, 32 runs; each factor at
its low (−1) or high (+1) level, the candidate's value in brackets:

| Factor | Where | Low | High | What it sets |
|---|---|---|---|---|
| `EARLY_MINE_TURN` | plan evaluation | 13 | 17 | the last game turn of E058's early mine bonus (15) |
| `EARLY_MINE_PER_CELLS` | plan evaluation | 2 | 4 | the active cells per extra point of that bonus (`MINE_PER_CELLS`, 3) |
| `GAP` | opening | 2 | 4 | the territories' gap at which the opening stops (3) |
| `STOP_TURN` | opening ties | 6 | 8 | the game turn where E133's tie playout stops (7) |
| `SCORE_TURNS` | opening score | 2 | 4 | the turns into the middle game at which the first turn's score counts the economy (3) |
| `MAX_TOWER_VARIANTS` | tactics | 4 | 12 | the enemy towers the chain to an HQ tries to take (8) |
| `MIN_TURNS_LEFT` | opening | 4 | 8 | the least turns a purchase has to pay back (6) |
| `SURPLUS_SHARE` | plan evaluation | 0 | 20 | E142's cost of banked gold above 30 from game turn 10 (0) |
| `IDLE_LEVEL` | plan evaluation | 2 | 3 | the highest level the idle term counts (3) |
| `OPENING_AFTER_CONTACT` | plan main | 0 | 2 | the cells a unit is expected to take after contact (0) |
| `CUTS_KEPT` | opening score | 4 | 12 | the enemy's cuts the first turn's exposure weighs (8) |
| `MAX_NODES` | tactics | 10,000 | 40,000 | the trainings one call of the cut finder may simulate (20,000) |
| `SHAPE_REACH` | plan evaluation | 1 | 2 | which joints the shape term counts: near ones, or all weighted by distance (1) |
| `BLOCK_NEIGHBOURS` | plan search | false | true | E044's blockers also on our free cells next to the cells replies enter (false) |
| `SPOT_REACH` | plan actions | 0 | 2 | E141's chains to unclaimed mine spots, up to this many trainings (0) |

Each run is screened against `ice-and-fire-v044`, 400 pairs on the run's own maps, with two
controls of the candidate itself.
