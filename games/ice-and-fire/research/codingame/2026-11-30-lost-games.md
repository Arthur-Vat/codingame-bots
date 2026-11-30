# v037's lost ranking games: how they were lost, and its mines

Asked by the owner on 2026-11-30: "Could you understand lost games? Propose a table to classify them. Try to analyze the decisive moment but also before. It seems we lose some games due to a bad economy (we still do not take every free mine spot, and do not build mines efficiently)", then: "I also notice we do not always take the mine spot next to the HQ and it seems again more critical."

Written by Claude from `ice-and-fire-v037`'s 168 ranking games on CodinGame (submission 41852465, 2026-11-29 and 30), fetched with `scripts/codingame.sh fetch` and read with `ice-and-fire-review`: `codingame` (the logs replayed by our engine: 167 of 168 agree, the other in the number of commands of one turn it refuses), `games` (every ply's board and metrics), and `codingame-moments` (the decisive moment of each loss). One game ended at its first ply and is left out: 167 games, 115 won and 52 lost. The scripts that read them are scratch work of the session, not committed.

**In short:** the decisive moment of a loss (a large cut in 31, an HQ threat in 17, at a median game turn 16) mostly finishes a game already lost: the material lead had turned for good a median 4 turns before, at game turn 12. Four kinds of loss: the first contact lost by game turn 12 (20 losses, 13 of them as blue), a collapse from a level or winning position to one large cut (12), a slow slide without a large cut (13, mostly against zasmu, most of them behind in mines), and a few others (7). Our economy has one clear fault and one general habit. The fault: as blue, our opening leaves the mine spot next to our HQ to nobody, and we build its mine in a third of our blue games, against 92% as red. The habit: a mine costs 15 gold and pays 4 a turn, yet a spot we hold waits a median 6 to 8 turns for its mine, and near the enemy we almost never build in our losses.

## The turning point

For each loss, the turning point is the first game turn at whose end our material lead (the review's `material`: gold, 3 × income, 4 × cells, army and 10 × towers) is −40 or less and stays below −20 to the end. 49 of the 52 losses have one, at a median game turn 12; the decisive moment comes a median 4 turns later. Losses and wins are level at game turn 8 (cells 25 to 25 in both), and part between turns 10 and 15 (at turn 15, our cells to the opponent's: 31 to 47 in losses, 49 to 31 in wins).

## The classification

Each loss is classed by what happened over the 3 turns before its turning point:

| Class | Losses | Turning point (median) | What happens | Opponents |
| --- | ---: | ---: | --- | --- |
| A. The first contact lost | 20 | game turn 11 | Level until about turn 9, then the first fights cost 5 to 39 cells and 20 to 120 of units' value in 3 turns; the cut or HQ threat that ends the game comes about 5 turns later. 13 of the 20 as blue | zasmu 7, Pduhard- 4, _iaz 3, others 6 |
| B. A collapse from level or ahead | 12 | game turn 15 to 16 | Level or ahead (by up to 77) 3 turns before, then a cut of 8 cells or more | zasmu 4, karliso 4, others 4 |
| C. A slow slide without a large cut | 13 | game turn 12 | The lead drains with no cut of 5 cells or more; 8 of 13 behind in mines at the turning point; ends with an HQ threat (7) or a cut (6), at a median turn 18 | zasmu 7, others 6 |
| C′. A slide, then a cut | 4 | game turn 16 to 17 | Behind by more than 20, then a cut | four players |
| D. No lasting turning point | 3 | none | Level or swinging, lost late | three players |

Every loss was against a player in the leaderboard's top 20, 46 of them against its top 6: 20 of 25 games against zasmu, 8 of 21 against _iaz, 7 of 19 against Pduhard-. None was lost on time, and none went to turn 100.

## Mine spots and mines

At the start of our ply, counting the cells of the board that are mine spots (an empty spot or a mine; a spot under a unit is not seen):

| Game turn | Group | Spots nobody owns | Ours: held / built | Theirs: held / built |
| ---: | --- | ---: | --- | --- |
| 8 | losses | 4.3 | 1.9 / 0.1 | 2.1 / 0.1 |
| 8 | wins | 5.2 | 2.1 / 0.2 | 2.5 / 0.1 |
| 12 | losses | 2.5 | 2.3 / 0.9 | 3.3 / 1.5 |
| 12 | wins | 3.0 | 3.2 / 1.3 | 3.0 / 1.3 |
| 15 | losses | 1.6 | 2.4 / 1.3 | 3.7 / 2.3 |
| 15 | wins | 2.0 | 4.0 / 2.5 | 3.1 / 1.6 |

We do not miss free spots early: at game turn 8 both sides hold about as many, and the gap opens with the land. But we are slow to build on what we hold:

| | Our losses | Our wins | zasmu, in the games it won against us |
| --- | ---: | ---: | ---: |
| Spots held that got a mine | 46% | 65% | 84% |
| Game turns from holding a spot to its mine (median) | 8 | 6 | 5 |
| Each ply, chance that a held empty spot more than 2 steps from the enemy gets a mine | 11% | 17% | 23% |
| The same within 2 steps of the enemy | 2% | 11% | 12% |

Gold is not what holds it back: on 86 to 91% of the plies that left a held spot empty, the side kept 15 gold or more. Behind in mines is a mark of our losses (52% of them at game turn 12, 27% of our wins), partly because they had lost land. Leaving spots empty is general: from game turn 7 to 20, a held spot stays empty about 22 spot-turns a game, for us and for our opponents alike (zasmu: 18), some 80 to 100 gold of income forgone by turn 20, so it is not what tells our wins from our losses, but it is gold every game leaves.

## The mine spot next to the HQ

The cell next to each HQ along its row, (1, 0) for red and (10, 11) for blue, is always a mine spot (RULES.md, "Mine spots"), the safest one a side has.

| | Its mine ever built | Built by game turn 15 |
| --- | ---: | ---: |
| Us as red, wins / losses | 93% / 92% | 91% / 92% |
| Us as blue, wins / losses | 43% / 33% | 36% / 19% |
| zasmu, both seats | 88% | 84% |

As blue we usually do not even own it: at the start of our ply of game turn 12 it is nobody's in 52 of our 85 blue games. As red, our opening trains on it on turn 1 (`TRAIN 1 1 0;TRAIN 1 1 1` in 82 of 82 red games); as blue it trains on (10, 10) and (10, 9) in 64 of 85, where red's mirror would be (10, 11) and (10, 10). The opening gives mine spots no weight (`opening/src/econ.rs`, `Params::spot`, 0), and it breaks ties between cells by their index (`assign.rs` and others), which the map's half-turn does not keep: red's lowest index is (1, 0), the spot, while blue's mirror of it has one of the highest. Red takes its HQ's spot by accident, and blue leaves it.

## What follows

- The HQ spot is a fault with a clear fix: tie-breaks that the half-turn keeps, so that blue plays red's mirror, and a weight for that spot. The seat study ([2026-11-28-level-one-units](2026-11-28-level-one-units.md), corrected 2026-11-29) found the turn 5 to 8 far training to be a matter of seat; class A's 13 blue losses of 20 may share a cause.
- Building faster on held safe spots is the general gain: a mine pays for itself in under 4 turns.
- Classes A and B are fights: the first contact and the cut not foreseen ([E125](../../journal/E125-all-in-walls.md) modeled those cuts without gain).
