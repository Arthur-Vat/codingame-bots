# v038's losses to older releases: what the search saw before them

The owner's idea (2026-12-03): "play games against much weaker bots (like release 15, 20, 25) and analyze lost games", then, after E134, "Study the seen slides" and "Write it up, then choose".

Written by Claude from three local matches of `ice-and-fire-v038` (E133's candidate, which waits on its pull request under ADR 0062) against `ice-and-fire-v015`, `v020` and `v025`: 1,000 seat-swapped pairs each, in `ice-and-fire-arena` at this machine's calibration (time scale 0.256, tolerance 6 ms). The losses were read with `ice-and-fire-review games` (every ply's metrics and the decisive moments) and judged with v038's own search built with `--features analysis` (modes `surprise` and `judge`). The scripts, the position banks and a table of every loss are in [2026-12-03-losses-to-older-releases/](2026-12-03-losses-to-older-releases/README.md).

**In short:**
- v038 scores 95.5%, 95.3% and 91.6% against the three (+529, +525 and +416 Elo); its 351 losses are a test bank of positions where a bot of our own line beat it.
- The losses look like [v037's on CodinGame](codingame/2026-11-30-lost-games.md): 133 of the 351 lost at the first contact (turning point by game turn 11; about half against v015 and v020, a quarter against v025), the rest mostly collapses and slides, more of them slow slides against v025.
- **The cuts.** The first large cut against v038 comes at game turn 11 to 15, takes a median 18 to 20 cells, and is a chain of trainings (median 4 to 5, a third more than 5, mostly level 1) after about 3 moves, with gold the opponent saved for it (median 44 to 74 a turn before, 62 to 96 when it cuts).
- **Missed or foreseen.** On v038's ply before that cut, 109 of the 232 cuts were missed: the search expected about level (median +33, −11 and +14) and the real reply scored a median −202 to −257; it was among the replies the search models in none of the 109. The other 123 were foreseen: the search already expected −332 to −374 (medians): the position was lost before the cut.
- **The slides.** Of the decisive moments (the first large cut, HQ threat or debt against us), 128 of 318 came after a large miss, 180 at the end of a slide the search saw (an expected score of −50 or worse, with no large miss), 10 neither. A slide lasts a median 3 to 7 turns from the last ply the search expected level or better. Ten times the search finds a plan 50 better than the normal search on only 4% to 7% of the slide's plies (median gain 0).
- **How slides start.** At the slide's start, v038 trails in income (−2 to −3, against +1 to +3 in won games at the same turns) with a smaller material lead, and against v025 the opponent holds much more gold (36 against 13 in wins).
- v038's land hangs on one neck in won and lost games alike: its largest cut is 92% to 95% of its cells at game turns 8 to 11.

## The matches

| Opponent | Score of v038 | Losses | Elo of v038 (95%) | Timeouts, v038 / opponent |
| --- | ---: | ---: | --- | --- |
| v015 | 95.5% | 91 | +528.7 [+495.3, +569.2] | 5 / 10 |
| v020 | 95.3% | 93 | +524.7 [+491.0, +565.8] | 12 / 16 |
| v025 | 91.6% | 167 | +416.2 [+389.4, +446.9] | 7 / 9 |

Seeds 20015, 20020 and 20025; no draws. The opponents are our own earlier releases, so they share our evaluation's ideas and the bank shows what beats v038 within its own family, not what the top players do.

## How the games were lost

Each loss is classed as in [v037's lost games](codingame/2026-11-30-lost-games.md), by the 3 turns before its turning point (the first game turn whose material lead is −40 or less and stays below −20):

| Class | v015 | v020 | v025 |
| --- | ---: | ---: | ---: |
| A. The first contact lost (turning point by game turn 11) | 50 (31 as blue) | 43 (19 as blue) | 40 (14 as blue) |
| B. A collapse from level or ahead (a cut of 8 cells or more) | 19 | 15 | 33 |
| C. A slow slide without a cut of 5 cells | 7 | 10 | 43 |
| C′. A slide, then a cut | 8 | 13 | 25 |
| D. No lasting turning point | 2 | 0 | 19 |
| v038 timed out | 5 | 12 | 7 |
| Turning point, median game turn | 11 | 11 | 15 |

The median material lead at the start of blue's ply of each game turn shows how fast: against v015 +24 at turn 8, −26 at turn 10 and −142 at turn 12; against v020 +4, −33 and −81; against v025 +8, 0 and −19, then −50 at turn 15.

## The first large cut

The first cut of 8 cells or more against v038 (the review's "large cut" moment), in the losses that have one:

| | v015 | v020 | v025 |
| --- | ---: | ---: | ---: |
| Losses with a large cut | 72 | 66 | 94 |
| Game turn, median (quartiles) | 11 (10, 13) | 12 (10, 15) | 15 (12.5, 17) |
| Cells lost, median | 18 | 18 | 20 |
| Trainings in the cutting ply, median (quartiles) | 5 (4, 6) | 4 (3, 6) | 5 (4, 6) |
| More than 5 trainings | 25 | 21 | 35 |
| Units trained, levels 1 / 2 / 3 | 283 / 49 / 24 | 219 / 33 / 45 | 338 / 46 / 109 |
| Moves in the cutting ply, median | 3 | 3 | 3 |
| The opponent's gold at the start of the ply, median | 70 | 62.5 | 96 |
| Its gold one turn before, median | 44 | 47 | 74 |
| Our cells, and our largest cut, before it (medians) | 37, 34 | 37.5, 30.5 | 41, 33 |

The plan bot's reply model looks for cuts of up to `CUT_LENGTH` (5) trainings and keeps the 3 best (`REPLY_CUTS`), on the board after our turn, before any move of the opponent's.

**Missed or foreseen.** `surprise` (600 tries) on v038's ply before the cut, with the real reply. Missed: the real reply scored 50 or more below the expected score.

| Opponent | Group | Cuts | Expected (median) | After the real reply | Trainings | With a level 3 | Moves | Real reply modeled |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| v015 | missed | 40 | +33 | −222 | 5 | 5 | 3 | 0 |
| v015 | foreseen | 32 | −332 | −299 | 5 | 13 | 3 | 3 |
| v020 | missed | 33 | −11 | −257 | 4 | 10 | 3 | 0 |
| v020 | foreseen | 33 | −374 | −313 | 5 | 19 | 4 | 0 |
| v025 | missed | 36 | +14 | −202 | 5 | 21 | 3 | 0 |
| v025 | foreseen | 58 | −354 | −312 | 5 | 33 | 3 | 2 |

The missed cuts are the ones a better reply model could change: the search thought the position level, and the cut that ended it was outside the replies it models. They have the same number of trainings and moves as the foreseen ones, and fewer level-3 trainings. The foreseen cuts came in positions already lost.

**The neck.** At the start of the opponent's plies of game turns 8 to 11, v038's largest cut is 92% to 95% of its cells, in won games as in lost ones; by turn 11 it is smaller in the losses (28 to 30 cells against 35 to 37) because v038 holds less land. The opponent's gold at turn 11 does not tell losses from wins either (36 against 55 for v015, 39 against 48 for v020, 43 against 40 for v025): it saves for the cut in the turn or two before it.

## Before the decisive moment

The decisive moment is the first large cut, HQ threat or debt against v038. Over its own plies before it (`surprise` on every ply of v038 from game turn 6, 5,493 plies):

| Opponent | Decisive moments | After a large miss (−100 or worse) | A slide (expected −50 or worse, no large miss) | Neither |
| --- | ---: | ---: | ---: | ---: |
| v015 | 86 | 44 | 40 | 2 |
| v020 | 80 | 42 | 35 | 3 |
| v025 | 152 | 42 | 105 | 5 |

**The slides the search saw.** The median expected score at v038's ply k turns before the moment:

| Opponent | 8 | 6 | 4 | 3 | 2 | 1 | Turns from the last ply expected at 0 or better, median (quartiles) | Never at 0 or better |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: |
| v015 | −15 | −27 | −24 | −30 | −68 | −439 | 3 (2, 6.5) | 7 of 40 |
| v020 | −65 | −42 | −80 | −121 | −147 | −536 | 7 (3, 10.75) | 7 of 35 |
| v025 | −30 | −70 | −95 | −123 | −234 | −652 | 6 (3, 9) | 25 of 105 |

**More search does not stop them.** `judge` on the slides' plies (from the last one expected at 0 or better to the moment: 268, 271 and 799 plies), at 600 tries and at 6,000:

| Opponent | Plies | 6,000 tries find a plan 50 better than 600 tries | Median gain |
| --- | ---: | ---: | ---: |
| v015 | 268 | 19 (7%) | 0 |
| v020 | 271 | 10 (4%) | 0 |
| v025 | 799 | 44 (6%) | 0 |

At 600 tries, about the search v038 ran in the game, `judge` plays the plan v038 played (or one that starts the same way) in 57% to 64% of these plies, and scores another plan 50 better than the played one in 10% to 15%: that much is the search's own noise. Ten times the tries add a plan 50 better on 4% to 7% of the plies.

**How the slides start.** At the start of v038's ply at the slide's first turn, ours less the opponent's (medians), against won games drawn at the same game turns:

| | v015: slides / wins | v020: slides / wins | v025: slides / wins |
| --- | --- | --- | --- |
| Slides with a start, median game turn | 33, turn 10 | 28, turn 9 | 80, turn 13 |
| Income | −3 / 0 | −2 / +1 | −3 / +3 |
| Cells | +2 / +4.5 | −1 / +1 | 0 / +5 |
| Material | +24 / +33.5 | −1.5 / +14 | +14.5 / +65 |
| Mines | −1 / 0 | 0 / 0 | −1 / 0 |
| The opponent's gold | 18 / 18 | 20.5 / 17 | 36 / 13 |

The slides start behind in income, often with a mine fewer, and against v025 with an opponent that banks; the search sees the position as worse and has no plan that it scores much better.

## What follows

- **A reply model that sees the missed cuts.** The 109 missed cuts (in `banks/cuts-*.bank`, marked `missed` in `games.csv`) are positions where the search expected level and the real reply was not among those it models. Whether a wider reply model would have modeled them can be measured offline with `surprise` on these banks before any match. A first probe, with longer reply cuts (`REPLY_CUT_EXTRA` 3, up to 8 trainings) and twice as many kept (`REPLY_CUTS` 6), modeled the real reply in none of the 109 and still missed 90 of them (33 of 40, 31 of 33 and 26 of 36): the search expected a little worse (median −14, −26 and −56) but not the cut that came. The real cuts come after about 3 moves, and the reply model looks for cuts on the board before the opponent's moves; E125 (walls) and E131 (level-3 cuts) changed the reply model before without gain.
- **The slides are not a search problem.** Ten times the search hardly helps, and two weight fits (E116 accepted, E134 dropped) took what the current terms can give. What the slides start with, a lower income and a mine fewer, points at the economy of game turns 8 to 13, as v037's lost games did on CodinGame.
- The first-contact losses (class A) are half of the bank, as on CodinGame, and more often as blue against v015.

## Method and files

The pipeline, the commands and what each file holds are in [the folder's README](2026-12-03-losses-to-older-releases/README.md). The records and game files are not committed (2.3 MB and more); the arena regenerates the matches from the seeds, up to the bots' time-bound searches. So the tables built from them (the classes, the first large cut, the neck, the expected score before the moment and the slides' start) cannot be rechecked from the folder alone; those built from the banks' `surprise` and `judge` outputs and from `games.csv` can.
