---
id: E135
date: 2026-12-03
pull_request: "none: the dropped entry lands from a branch of main (ADR 0062)"
parent: ice-and-fire-v038
hypothesis: The pressure term counts a side's gold and one turn of income against the cost of its chain to the enemy HQ, so a mine's 15 gold costs twice and its income almost nothing there (E111); counting two or three turns of income lets mines and land pay back within the strike's horizon, so that v038 keeps its income up at game turns 8 to 15, where its losses to older releases start to slide, and beats ice-and-fire-v038.
short: "The pressure term counting two or three turns of income rather than one, so that mines and land pay back within the strike's horizon, beats `ice-and-fire-v038`"
change: On E133's branch (candidate ice-and-fire-v038, waiting under ADR 0062) with E133's review nits, the plan bot's evaluation adds to each side's pressure term what it gains when its margin counts `PRESSURE_TURNS` turns of income (`horizon_gain`, `bots/plan/src/eval.rs`), at the pressure term's weight, from game turn `PRESSURE_FROM` to `PRESSURE_UNTIL`.
release: none
sprt: "not run: every variant below v038 in the screening"
elo: none
pairs: none
full_time: none
screening: "every variant lost in screening (k2 −41.9, k3 −81.4, k3 at game turns 8 to 15 −51.6; control −7.4; 800 pairs)"
decision: dropped
cg_rank: none
---

## Why

The owner chose the middle-game economy (2026-12-03, "Middle-game
economy") after the study of v038's losses to v015, v020 and v025
([research/2026-12-03-losses-to-older-releases.md](../research/2026-12-03-losses-to-older-releases.md)):
180 of 318 decisive moments end slides the search saw, which ten times the
search does not stop, and the slides start behind in income (−2 to −3,
against +1 to +3 in won games at the same turns) with a mine fewer and
less land.

Mines were tried many times. E058 (accepted) counts a safe mine more until
game turn 15; E111's larger bonus at game turns 9 to 14 changed nothing,
and its measure found why: the shared evaluation counts gold once as
material and again in the pressure term (how far a side is from paying
for its chain to the enemy HQ), so 15 gold spent on a mine costs about 30
while its 4 of income bring about 16. E113 then counted gold less at those
turns, and lost.

This experiment changes the pressure term itself: a side's margin
(gold + income − the chain's cost) counts `PRESSURE_TURNS` turns of income
rather than one, as Magus's "time to win" did (research README). A mine
then costs 15 of pressure and gives back 4 a turn of the horizon; land
and upkeep count the same way. The standing threat, the threatened cells
and the reach keep one turn.

## The variants

| Variant | `PRESSURE_TURNS` | Game turns |
| --- | ---: | --- |
| control | 1 | (v038 with E133's nits) |
| k2 | 2 | all |
| k3 | 3 | all |
| k3mid | 3 | 8 to 15 |

## Screening

Run 47102921392 on GitHub, 800 pairs a variant against
`ice-and-fire-v038` on the run's own maps, 4 shards, at CodinGame's speed:

| Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- |
| control | −7.4 [−18.5, +3.7] |
| k2 | −41.9 [−56.8, −27.1] |
| k3 | −81.4 [−97.3, −65.8] |
| k3mid | −51.6 [−67.6, −35.9] |

No faults but one timeout of the baseline. Before it, 40 local pairs of
k3mid against v038 (seed 135, time scale 0.256): k3mid built 2.31 mines a
game at game turns 8 to 15 against v038's 2.05, and 3.62 in all against
3.61.

## What was learned

Dropped: every variant loses, the more the longer the horizon. Counting
income in the margin makes the search value the gold it keeps for a strike
less, for both sides, and it builds only a few more mines for it. Keeping
gold, as the pressure term counts it today, is worth much: what E111 and
E113 saw from the other side (a mine's bonus did not outweigh it, gold
counted less lost).

zasmu does not keep less gold than we do. The study of its mines that the
owner asked for during the screening
([research/codingame/2026-12-03-zasmu-mines.md](../research/codingame/2026-12-03-zasmu-mines.md))
finds that at game turns 8 to 15 it builds as many buildings a turn as we
do but more of them mines (0.32 mines and 0.60 towers a turn as red,
against v037's 0.23 and 0.69), builds a mine on a third of its plies with
15 gold and a free spot (we on a fifth; with 50 gold or more 36% against
11% to 15%), and holds more land (41 cells against 35 at game turn 14),
while keeping as much gold.

The code stays on the branch `claude/ice-and-fire-e135-income-horizon`
(the control at commit `15f29236`, the variants after it), which also holds
E133's review nits for the next experiment built on its pull request.
