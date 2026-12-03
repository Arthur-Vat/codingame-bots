# Towers against zasmu's, again: where ours fall

Asked by the owner on 2026-12-03: "I want to improve tower placement, make sure towers are effective. Could you compare with zasmu first?"

Written by Claude from the games of [zasmu's mines](2026-12-03-zasmu-mines.md): the collection's 2,716 games against zasmu (data branch `claude/codingame-games` at 9002d1fc), replayed by our engine without a disagreement and read with `ice-and-fire-review games`. Every tower built is read off the game files' boards: 49,486 towers. It updates [the first tower study](2026-11-28-towers.md) (v014 to v034, 1,038 games) with v034 to v037. Where the two measure the same thing they agree: ours have no effect on the enemy's next turn in 11% of cases (7% in the first study), zasmu's in 46% (46%).

**How a tower is measured.** The enemy's next turn is modelled on the board after the tower's ply (`towers.py`): the enemy's cheapest chain of trainings into each of our cells, at 10, 20 or 30 gold by the level the cell needs (`RULES.md`, "Capture"), within the gold it has at the start of its ply. The chain starts from the enemy's active cells, and each enemy unit's one step counts as a free first step.
- **Reach:** our cells the enemy can enter that way.
- **Cut:** the most of our active cells that one such chain takes or cuts off from our HQ.
- **A tower's effect:** the same model run again with the tower removed. This model is simpler than the plan bot's (one chain, no moves after the first step).

**Seats.** Comparisons are within a seat, as in the mines note. The first table shows red: zasmu's 264 games against v037's 972. The blue figures (zasmu 2,452 games, v037 53, v034 to v036 106) agree, and `report.py` prints them. The tables on early towers pool both seats and v034 to v037.

**In short:**
- **When they are built.** zasmu builds more towers in all (12.5 a game as red against v037's 9.9). It builds fewer than we do at game turns 9 to 14 (0.51 a turn against 0.67) and more from turn 15 (0.99 against 0.69).
- **Effect on the enemy's next turn.** Ours do more: they save 3.76 cells of the enemy's best chain cut, zasmu's 1.62, and none of ours in 11% of cases against 46% of zasmu's. zasmu's extra towers are walls: two or more in a ply 66% of the time (ours 42%), and 43% have three or more of their cells already protected (ours 12%).
- **How long they last.** Ours last less: 80% stand five turns later, zasmu's 92%, and their zones are kept 81% of the time against 88%. The gap is at game turns 1 to 14.
- **The front at game turns 7 to 10.** With material level (lead −29 to +29), our towers on a cell next to the enemy's land:
  - stand five turns later 56% of the time (zasmu's 90%), and their zone is kept 60% of the time (zasmu's 90%);
  - two steps back, ours stand 80% of the time and keep their zone 80% of the time (zasmu's 96% and 93%);
  - we put 61% of these towers on the front, zasmu 53%.
- **How they fall.** The enemy trains a level 3 on the tower's own cell (92% of those that fall), a median 4 turns after the build, when it holds 46 gold. That ply takes a median 3 of our active cells. The enemy's gold at the build and the enemy cells and units around do not tell the towers that fall from those that stand.
- **Near our own HQ.** 15% of ours stand within 3 steps of our own HQ (24% at game turns 15 to 20, 31% after), zasmu's 2%. E110 showed that not building them loses.

## All towers, as red, by game turn of the build

zasmu / v037. zasmu won 84% to 94% of these games, so from game turn 15 the figures compare the winning side's towers with the losing side's. For example, the enemy's gold at the next turn is 87 for ours and 48 for zasmu's at game turns 15 to 20. The fair comparison is the early one, in the next section.

| | Turns 1 to 8 | 9 to 14 | 15 to 20 | 21 and later |
| --- | --- | --- | --- | --- |
| Towers | 209 / 686 | 795 / 3,854 | 1,372 / 3,398 | 928 / 1,725 |
| Towers a turn of a game still going | 0.10 / 0.09 | 0.51 / 0.67 | 0.99 / 0.69 | 0.89 / 0.51 |
| Gold at the start of the ply (median) | 17 / 17 | 41 / 37 | 59 / 60 | 73 / 54 |
| The enemy's gold at its next ply (median) | 26 / 23 | 39 / 39 | 48 / 87 | 68 / 143 |
| Our cells saved from the enemy's reach | 4.20 / 4.09 | 3.10 / 3.39 | 1.05 / 1.84 | 0.48 / 1.42 |
| Our cells saved from its best chain cut | 3.90 / 3.25 | 2.77 / 4.83 | 1.08 / 3.27 | 0.90 / 2.53 |
| Gold added to its chain to our HQ | 8.0 / 13.1 | 11.1 / 16.9 | 7.0 / 18.0 | 4.6 / 15.3 |
| No effect on the next turn | 0% / 0% | 17% / 7% | 53% / 14% | 71% / 22% |
| On a cell next to the enemy's land | 53% / 81% | 31% / 28% | 22% / 16% | 21% / 17% |
| 2 steps from it | 47% / 18% | 46% / 40% | 27% / 23% | 22% / 24% |
| 4 steps or more | 0% / 0% | 11% / 16% | 28% / 45% | 41% / 49% |
| Within 3 steps of its own HQ | 0% / 0% | 1% / 4% | 2% / 24% | 4% / 31% |
| A joint in its zone | 81% / 76% | 56% / 46% | 39% / 40% | 33% / 45% |
| 3 or more of its cells already protected | 0% / 0% | 10% / 5% | 49% / 17% | 70% / 25% |
| Two or more towers in the ply | 0% / 0% | 39% / 39% | 81% / 52% | 81% / 44% |
| Standing 5 turns later | 94% / 58% | 91% / 78% | 92% / 87% | 91% / 92% |
| Its zone kept 5 turns later | 92% / 63% | 90% / 78% | 89% / 90% | 82% / 92% |

A tower's zone is its cell and its active neighbours, the cells it protects (`RULES.md`, "Protection"). A joint is an active cell whose loss cuts others off from the HQ.

## Early towers at a level lead

Towers built at game turns 7 to 10, by the side's material lead at the start of its ply and by steps from the enemy's land (both seats; ours are v034 to v037), from `cond.py`:

| Lead | Group | Placement | Towers | Standing 5 turns later | Zone kept 5 turns later | Cut cells saved | Reach cells saved |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| −29 to +29 | zasmu | on the front | 2,050 | 90% | 90% | 3.60 | 3.17 |
| −29 to +29 | zasmu | 2 steps | 1,681 | 96% | 93% | 4.10 | 3.67 |
| −29 to +29 | zasmu | 3 steps or more | 102 | 97% | 96% | 3.29 | 2.69 |
| −29 to +29 | us | on the front | 1,612 | 56% | 60% | 3.96 | 4.31 |
| −29 to +29 | us | 2 steps | 887 | 80% | 80% | 4.75 | 4.55 |
| −29 to +29 | us | 3 steps or more | 145 | 87% | 82% | 4.93 | 2.92 |
| −30 or less | zasmu | on the front | 50 | 77% | 66% | 3.50 | 3.40 |
| −30 or less | us | on the front | 173 | 75% | 71% | 4.69 | 4.26 |
| −30 or less | us | 2 steps | 172 | 85% | 85% | 5.87 | 4.67 |

Behind by 30 or more, zasmu's towers on the front fall as often as ours (77% and 75% stand). At a level lead, zasmu's stand and ours do not. The gap is specific to these turns: towers on the front built at game turns 11 to 14 at a level lead stand 71% of the time for both.

Ours two steps back save more cells of the enemy's next cut than ours on the front (4.75 against 3.96). From there a tower still protects the front cells next to it, and a level 3 must take one of those cells before it can reach the tower.

## How they fall

The towers of the table above that were taken within five turns, and the enemy ply that took them (`fall.py`):

| | zasmu's on the front (164) | zasmu's 2 steps or more (61) | Ours on the front (613) | Ours 2 steps or more (172) |
| --- | ---: | ---: | ---: | ---: |
| Turns after the build (median) | 3 | 4 | 4 | 4 |
| The enemy's gold at the start of that ply (median) | 43 | 58 | 46 | 30 |
| Level-3 trainings in that ply | 0.93 | 1.21 | 0.92 | 0.13 |
| Trainings in that ply | 1.98 | 2.52 | 1.54 | 0.77 |
| Cells the enemy captured in that ply | 2.42 | 3.28 | 2.27 | 2.52 |
| Our active cells lost in that ply (median) | 3 | 5 | 3 | 2 |
| The level 3 trained on the tower's own cell | 92% | 75% | 92% | 9% |

A tower falls only to a level 3 (`RULES.md`, "Capture"), and a level 3 stood on the cell in every case. A tower on the front is next to the enemy's land, so the enemy can train a level 3 on its cell directly, and did in 92% of the falls. Ours further back were taken by a level 3 that moved onto the cell in 91% of the falls. zasmu's further back were mostly trained on (75%), probably once the land in front of them had been taken.

At the build, the towers that are taken within five turns and those that are not (`why.py`; "not taken" includes the 5% of our front towers lost otherwise):
- For ours on the front, the enemy's gold at its next ply is 23 for the taken against 24, and the enemy cells next to the tower 1.08 against 1.11. The enemy holds a level 3 within 2 steps after its next ply in 4% against 2%: the level 3 comes later, once the enemy has saved for it. Our own gold at the build is lower for the taken: 17 against 23.
- For ours two steps back, the enemy holds a level 3 within 2 steps after its next ply in 20% of the taken against 4%: these fall to a level 3 already near.

## What follows

- **[E137](../../journal/E137-front-towers.md)** (dropped: front10 −6.5, front20 −28.3, control +4.3 against v038). At game turns 7 to 14, a tower on a cell next to the enemy's land counted less when the enemy can pay a level 3 within two turns, so that the search builds it one step back (two steps from the enemy's land). A tower on the front can be taken by one level-3 training on its cell. One step back, the enemy first has to take a protected cell, or bring a level 3 next to it.
- **The limits of this comparison.** Towers on the front stand where the fight is, so this study cannot say that the same tower one step back would have stood. And at a level lead zasmu still wins 85% of these games against our 16%, so the stand rates also reflect who wins the fight around the tower. E137 tested whether building one step back helps: it did not.
- **Later in the game.** zasmu's walls from game turn 15 (overlapping, built two or more a ply) and our towers near our HQ are covered by E068 (the tower wall, accepted), E110 (no towers near the HQ, lost), E129 (distinct protected cells, inconclusive) and E136 (fewer idle towers, lost).

## Method and files

The scripts are in [2026-12-03-zasmu-towers/](2026-12-03-zasmu-towers/towers.py) (Python 3, standard library only). Copy them into a working folder that holds the records (`rec/`), the game files (`gf/`) and `rows.pkl` from [the mines note's](2026-12-03-zasmu-mines.md) `load.py`, and run them there in this order:
1. `python3 towers.py <data>/ice-and-fire` (the towers, `towers.pkl`);
2. `python3 report.py` (the first table, both seats);
3. `python3 cond.py` (the lead table, game turns 7 to 10 and 11 to 14);
4. `python3 why.py` (what tells falls from stands; writes `early.pkl`);
5. `python3 fall.py` (the falls).
