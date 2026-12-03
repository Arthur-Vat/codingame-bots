---
id: E135
date: 2026-12-03
pull_request: "#NN"
parent: ice-and-fire-v038
hypothesis: The pressure term counts a side's gold and one turn of income against the cost of its chain to the enemy HQ, so a mine's 15 gold costs twice and its income almost nothing there (E111); counting two or three turns of income lets mines and land pay back within the strike's horizon, so that v038 keeps its income up at game turns 8 to 15, where its losses to older releases start to slide, and beats ice-and-fire-v038.
change: On E133's branch (candidate ice-and-fire-v038, waiting under ADR 0062) with E133's review nits, the plan bot's evaluation adds to each side's pressure term what it gains when its margin counts `PRESSURE_TURNS` turns of income (`horizon_gain`, `bots/plan/src/eval.rs`), at the pressure term's weight, from game turn `PRESSURE_FROM` to `PRESSURE_UNTIL`.
release: pending
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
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

Pending.
