# zasmu's mines at game turns 8 to 15, against ours

Asked by the owner on 2026-12-03, during E135's screening: "could you also analyze how zasmu plays mines in these turns? We should have more data now".

Written by Claude from the collection's 2,716 games against zasmu (data branch `claude/codingame-games` at 9002d1fc: 2,306 test games, 264 ranking games, 146 replays), all replayed by our engine without a disagreement (`ice-and-fire-review codingame`, then `games` for every ply's metrics). Our side is grouped as v037 (1,025 games) and v034 to v036 (628). Most test games put zasmu blue and us red, so every comparison is within a seat: as red, zasmu's 264 games against v037's 972; as blue, zasmu's 2,452 against v037's 53 and v034 to v036's 106. Figures are means at the start of the side's ply. The scripts are in [2026-12-03-zasmu-mines/](2026-12-03-zasmu-mines/load.py) (`load.py`, `common.py`, `mines.py`, `mines2.py`): copy them into a working folder that holds the records (`rec/`) and game files (`gf/`), run `python3 load.py <data>/ice-and-fire`, then the other two.

**In short:**
- zasmu holds more mines from game turn 10 and keeps building after turn 11, where we slow down: 1.66 against v037's 1.21 at turn 12 as red, 2.61 against 1.79 at turn 15.
- As red, it builds as many buildings a turn as we do at game turns 8 to 15 (0.92), but more of them mines: 0.32 mines and 0.60 towers a turn as red, against v037's 0.23 and 0.69.
- With 15 gold or more and a free spot at home, it builds a mine on 33% to 37% of its plies, we on 17% to 23%; with 50 gold or more, 36% against 11% to 15%.
- It does not keep less gold: with 50 gold or more it spends 41 of 68, v037 36 of 70, and it holds as much or more gold later (53 against 50 at turn 14 as red). Its income comes from more land (41 cells against 35 at turn 14) as well as mines, with more upkeep (more level-2 and level-3 units).
- Its mines tell its wins from its losses (1.74 against 1.23 at turn 12 as red); ours do not (v037 1.06 in wins, 1.24 in losses).

## Mines held and built

Mines on active cells at the start of the side's ply:

| Seat | Group | Turn 8 | 10 | 11 | 12 | 13 | 15 | 18 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| red | zasmu | 0.28 | 0.71 | 1.20 | 1.66 | 1.98 | 2.61 | 3.12 |
| red | v037 | 0.07 | 0.48 | 0.88 | 1.21 | 1.45 | 1.79 | 1.97 |
| red | v034 to v036 | 0.04 | 0.38 | 0.74 | 1.00 | 1.23 | 1.56 | 1.68 |
| blue | zasmu | 0.15 | 0.93 | 1.43 | 1.84 | 2.19 | 2.78 | 3.27 |
| blue | v037 | 0.15 | 0.60 | 0.85 | 0.96 | 1.02 | 1.16 | 1.44 |
| blue | v034 to v036 | 0.22 | 0.74 | 0.97 | 1.13 | 1.26 | 1.40 | 1.58 |

Mines built a ply, by game turn:

| Seat | Group | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 to 18 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| red | zasmu | 0.25 | 0.10 | 0.33 | 0.49 | 0.46 | 0.29 | 0.37 | 0.32 | 0.20 | 0.15 to 0.17 |
| red | v037 | 0.07 | 0.11 | 0.29 | 0.40 | 0.34 | 0.24 | 0.18 | 0.16 | 0.09 | 0.06 to 0.08 |
| blue | zasmu | 0.15 | 0.29 | 0.49 | 0.50 | 0.41 | 0.37 | 0.34 | 0.28 | 0.23 | 0.14 to 0.20 |
| blue | v037 | 0.15 | 0.13 | 0.32 | 0.25 | 0.11 | 0.06 | 0.12 | 0.08 | 0.12 | 0.04 to 0.08 |

As red we build at zasmu's pace to game turn 9 and somewhat slower at turns 10 and 11 (0.40 and 0.34 against 0.49 and 0.46); from turn 12 the gap widens.

## When a mine could be built

Game turns 8 to 15, plies with 15 gold or more and a free mine spot on an active cell: the share that build a mine, by the gold at the start of the ply.

| Seat | Group | All | 15 to 29 | 30 to 49 | 50 to 79 | 80 or more |
| --- | --- | --- | --- | --- | --- | --- |
| red | zasmu | 0.33 (1,681) | 0.23 | 0.43 | 0.36 | 0.32 |
| red | v037 | 0.23 (6,823) | 0.19 | 0.30 | 0.16 | 0.11 |
| red | v034 to v036 | 0.20 (3,710) | 0.16 | 0.26 | 0.16 | 0.08 |
| blue | zasmu | 0.37 (16,025) | 0.29 | 0.44 | 0.38 | 0.30 |
| blue | v037 | 0.17 (334) | 0.17 | 0.20 | 0.11 | 0.11 |
| blue | v034 to v036 | 0.19 (685) | 0.24 | 0.18 | 0.13 | 0.09 |

Free spots are not what we lack as red: at game turns 8 to 14 we hold as many as zasmu or more (2.1 to 2.7 as red against its 1.7 to 2.4, at the start of game turns 8, 10, 12 and 14, printed by `mines.py`).

**The rich plies.** With 50 gold or more and a free spot at game turns 8 to 15:

| Seat | Group | Plies | A mine | A training | A tower | Gold spent, of | The enemy's gold |
| --- | --- | ---: | ---: | ---: | ---: | --- | ---: |
| red | zasmu | 270 | 0.36 | 0.61 | 0.48 | 41 of 68 | 20 |
| red | v037 | 1,113 | 0.15 | 0.58 | 0.60 | 36 of 70 | 26 |
| blue | zasmu | 3,594 | 0.36 | 0.55 | 0.52 | 39 of 72 | 25 |
| blue | v037 | 63 | 0.11 | 0.57 | 0.62 | 34 of 70 | 35 |

Neither side could pay for a chain to the enemy HQ on these plies (`hq_gap` 0 on 1% or less, printed by `mines2.py`). zasmu spends a little more, and on mines where we build towers.

**A turn's spending at game turns 8 to 15** (a ply's mean):

| Seat | Group | Level-1 | Level-2 | Level-3 | Towers | Mines |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| red | zasmu | 0.47 | 0.15 | 0.13 | 0.60 | 0.32 |
| red | v037 | 0.59 | 0.08 | 0.10 | 0.69 | 0.23 |
| blue | zasmu | 0.53 | 0.14 | 0.14 | 0.61 | 0.36 |
| blue | v037 | 0.72 | 0.09 | 0.08 | 0.74 | 0.15 |

## The economy around them

| Seat | Group | Turn | Free spots | Mines | Income | Cells | Gold | Upkeep | Units |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| red | zasmu | 10 | 2.39 | 0.71 | 26.3 | 29.8 | 33.9 | 6.3 | 5.6 |
| red | zasmu | 14 | 1.72 | 2.33 | 34.9 | 41.0 | 53.5 | 15.5 | 6.7 |
| red | v037 | 10 | 2.69 | 0.48 | 25.2 | 29.2 | 32.3 | 5.9 | 5.6 |
| red | v037 | 14 | 2.07 | 1.63 | 32.8 | 35.0 | 49.9 | 8.7 | 5.7 |
| blue | zasmu | 10 | 2.42 | 0.93 | 28.2 | 32.6 | 35.3 | 8.1 | 5.8 |
| blue | zasmu | 14 | 1.81 | 2.52 | 38.3 | 43.8 | 61.5 | 15.5 | 6.9 |
| blue | v037 | 10 | 2.00 | 0.60 | 26.2 | 30.2 | 32.8 | 6.4 | 5.8 |
| blue | v037 | 14 | 1.83 | 1.10 | 31.1 | 34.8 | 52.7 | 8.0 | 5.9 |

**Mines lost** (a side's count falls between its plies, game turns 8 to 20): zasmu 0.26 a game as red and 0.41 as blue, v037 0.17 and 0.13: zasmu's mines are riskier, the more so as blue.

**Mines in wins and losses** (at the start of game turn 12, then 15):

| Seat | Group | Won | Lost |
| --- | --- | --- | --- |
| red | zasmu | 1.74, 2.76 (219) | 1.23, 1.62 (40) |
| red | v037 | 1.06, 1.90 (155) | 1.24, 1.77 (810) |
| blue | zasmu | 1.93, 2.91 (2,129) | 1.20, 1.76 (302) |

A side ahead builds more mines, so these do not say that mines win.

## What follows

- E135 (the pressure term counting more turns of income) lost 42 to 81 Elo: the gold we keep is worth what the evaluation says, and zasmu keeps as much. The difference is in what the building budget buys at game turns 8 to 15, mines rather than towers, and in the land behind them.
- Towers are also our guard against the cuts we miss ([2026-12-03-losses-to-older-releases.md](../2026-12-03-losses-to-older-releases.md)); E075 (towers only when the enemy's next turn could take what they guard) came out level or weaker. A trade of towers for mines needs to keep the towers that guard a cut the enemy can pay for.
- Mine positions (how far from the front) are not measured here: the game files carry counts, not where each mine stands.
