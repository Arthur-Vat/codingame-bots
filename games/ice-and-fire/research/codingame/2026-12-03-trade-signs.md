# Lost trades against zasmu: signs, and what our search foresaw

Asked by the owner on 2026-12-03, after the study of [v038's losses to zasmu](2026-12-03-v038-losses.md): "is there any sign before we lose trades against zasmu?", then "Check what our search foresaw" and "Look one turn earlier".

Written by Claude from the same games: v038's 177 test games against zasmu on the data branch `claude/codingame-games` at 2810c73a, all with us as red, none repeating another. The judge is v038's own search: the plan bot's analysis build at the tag `ice-and-fire-v038`, run by `ice-and-fire-review codingame-surprise`, once as played and once with `--pass`.

These are observations of games, not tests. A sign says what came before a lost trade, not what caused it, and whether acting on it would help is for matches to say (a test day, [ADR 0067](../../../../docs/adr/0067-zasmu-test-days.md)).

**In short:**
- A lost trade is mostly zasmu cutting off our units, not a fight we lose: 78% of the units we lose in them are cut off, and in 63% of them we take nothing that turn.
- The clearest sign comes one turn ahead: zasmu keeping its gold. After it kept 90% or more of its gold, 21% of our contact turns lose a trade, against 12% after it spent more than half. Three smaller signs on our side keep an effect when all are fitted together: more units on the frontier, more level 3 units, and a larger single cut. All the signs together predict a lost trade only modestly (AUC 0.65 on held-out games).
- Our search foresaw 77% of the lost trades: zasmu's reply did no more than 20 worse than the worst reply it modeled. It missed 7% (50 or more worse), against 1% of other contact turns. Half of those misses needed zasmu's moves, which the search's replies do not model.
- The turn before looks the same as on other contact turns. In contact, the search models a large threat at every start of turn (about −150 in evaluation units), the modeled threat is about halved after our move, and it is back after zasmu's turn. What differs on a lost trade is the turn itself: after our move, the modeled threat is larger (−97 against −78 on other contact turns), and zasmu's reply does more damage (−73 against −42).

## Lost trades

The turns are our turns of game turns 5 to 30 where either side has units next to the other's active cells: 2,448 turns in 175 games. A turn is our ply and zasmu's reply. A **lost trade** is a turn where our unit exchange (`exchange` in the game files: the training cost of the enemy units we removed, less that of ours lost) falls by 20 or more. There are 361 (15%).

All of the loss comes on zasmu's ply. Of the training cost we lose there, 78% is units cut off from our HQ, 22% units taken in fights (`kept.py`). In 229 of the 361 (63%) we removed no unit of zasmu's that turn.

## Signs

Each sign is read at the start of our ply. The AUC says how well it alone sorts lost trades from other contact turns (0.5: not at all), with a 95% interval from resampling games.

| Sign at the start of our turn | AUC [95%] | Lost-trade rate: lowest third / highest third |
| --- | --- | --- |
| zasmu's gold | 0.60 [0.57, 0.62] | 9% / 20% |
| zasmu's kept share in its last turn | 0.60 [0.57, 0.63] | 9% / 20% |
| zasmu's gold rise since our last turn | 0.60 [0.57, 0.63] | 10% / 21% |
| our units next to its cells | 0.60 [0.57, 0.62] | 12% / 20% |
| our units on the frontier | 0.59 [0.57, 0.62] | 11% / 20% |
| our level 3 units | 0.59 [0.57, 0.61] | 12% / 26% |
| our cells zasmu can take or cut with its gold | 0.57 [0.55, 0.60] | 12% / 20% |
| the most cells one cell of ours would cut off | 0.57 [0.54, 0.60] | 12% / 19% |
| our frontier joints | 0.56 [0.53, 0.59] | 12% / 18% |
| our cells exposed to 30 gold | 0.52 [0.49, 0.56] | 14% / 15% |
| material lead | 0.53 [0.50, 0.56] | 12% / 14% |
| income lead | 0.43 [0.40, 0.46] | 18% / 12% |
| zasmu's level 2 and 3 units less ours | 0.41 [0.39, 0.44] | 18% / 10% |
| game turn | 0.51 [0.48, 0.54] | 15% / 15% |

Fitted together (a logistic fit on the standardised signs, intervals from resampling games), the signs that keep an effect are these. zasmu's kept share has an odds ratio of 1.62 [1.35, 1.95] per standard deviation. Our units on the frontier have 1.18 [1.04, 1.33], our level 3 units 1.19 [1.02, 1.40], and our largest single cut 1.15 [1.03, 1.33]. zasmu's gold turns below 1 once its kept share is in (0.70 [0.55, 0.86]): the two overlap. Our units on the frontier and level 3 units also measure how much is at stake, so these odds ratios need not mean anything beyond that. Fitted on half the games and scored on the other half, all the signs together reach an AUC of 0.65 (0.63 to 0.67 over 20 splits).

| zasmu in its last turn | Turns | Lost trades next [95%] | Its gold at our turn (median) |
| --- | ---: | --- | ---: |
| spent more than half its gold | 1,550 | 12% [10, 13] | 5 |
| kept 50% to 89% | 442 | 18% [15, 22] | 48 |
| kept 90% or more | 456 | 21% [18, 25] | 90 |

The sign comes one turn ahead only: two and three turns before a lost trade, zasmu's gold is as on other contact turns of the same game turns (medians 8 and 7, 5 and 6). zasmu keeps 90% or more in 19% of contact turns in our wins and in our losses alike, so its saving alone does not decide games.

## What our search foresaw

`codingame-surprise` gives, for each of our plies, the value the search expected for the turn played (the worst over the replies it models), the value after zasmu's real reply, and the position after our turn without a reply. The **surprise** is the real value less the expected one. Values are in the evaluation's units (a level-1 unit 10, an active cell 4, a unit of gold 1).

| What the search expected of zasmu's reply | Lost trades (357 judged) | Other contact turns (2,033 judged) |
| --- | ---: | ---: |
| foreseen (surprise above −20) | 77% | 85% |
| partly (−50 to −20) | 6% | 2% |
| missed (−50 or below) | 7% | 1% |
| a threat on our HQ, or beyond material | 10% | 12% |

On the lost trades with material values (320), the search expected a median of −100, and the reply did −91 (median surprise +16). None of zasmu's real replies was among the replies the search modeled.

The 25 missed lost trades cost more than the foreseen ones: 9.3 cells cut off and 4.6 taken on average, against 3.3 and 2.1. By the causes of `codingame-surprise`:
- 12 needed zasmu's moves (without them, under half the cells);
- 6 are found only by the wider cut finder (8 trainings, 20 cuts);
- 6 are found by neither finder;
- 1 the search's own finder finds.

### Had we passed

Judged with a pass (`WAIT`) in place of our move, on the lost trades where both runs have material values (207), the search rated the move played above passing in 98% of them (by a median of 102). The damage it modeled from the reply was smaller after our move than after a pass (median −80 against −132). The modeled threat was there at the start of our turn, and was lower after our move. "Above a pass" does not mean best: a move that leaves less of it may exist that the search did not find.

## The turn before

For turns where both our turn and the one before are judged with material values (170 lost trades, 1,066 other contact turns), these are the damages the search modeled from zasmu's worst reply. The damage is that worst value less the position before the reply. Means, with 95% intervals from resampling games:

| Damage modeled | Lost trades | Other contact turns |
| --- | ---: | ---: |
| start of the turn before (had we passed) | −144 [−165, −126] | −142 [−151, −134] |
| after our move of the turn before | −78 [−89, −69] | −81 [−87, −75] |
| start of the turn, after zasmu's turn (had we passed) | −166 [−184, −149] | −155 [−165, −145] |
| after our move of the turn | −97 [−110, −85] | −78 [−84, −73] |
| damage done by zasmu's reply | −73 [−88, −58] | −42 [−47, −38] |

Our move of the turn before raised the threat by more than 20 in 5% of the lost trades, as on other turns (5%). It lowered it by more than 20 in 57% (61%). zasmu's turn raised it by more than 20 in 69% (64%). The difference is at the turn itself: after our move, the modeled threat is larger, and zasmu's reply does more damage.

The start of a turn is judged with zasmu's gold at its reply. Part of what "zasmu's turn" adds is the gold it kept, as the signs above suggest.

## What follows for the bot

These are ideas to test, not conclusions: they come from observations, and only matches can test them.
- Most lost trades were foreseen by the search, which judged the move played better than passing. One idea to test is a change that leaves less of the modeled threat on turns when zasmu holds gold, rather than one that searches for replies the search does not see.
- The blind spots that remain are zasmu's moves next to our cells and longer chains of trainings: 7% of lost trades, the larger ones.
- A test day against zasmu ([ADR 0067](../../../../docs/adr/0067-zasmu-test-days.md)) can judge such a change. Self-play against v038 is unlikely to show it, since v038 keeps less of its gold unspent than zasmu ([30% against 37%](2026-12-03-v038-losses.md) at game turns 10 to 14 in our losses).

## Reproducing

The scripts are in [2026-12-03-trade-signs/](2026-12-03-trade-signs/) (Python 3 with numpy). Their inputs are those of the study of v038's losses: the game files (`ice-and-fire-review codingame`) and records of v038's test games against zasmu, in `gf38/` and `rec38/`. Then run, in the scripts' folder:
- `load.py DIR`, where `DIR` holds `gf38/` and `rec38/` (`../loss` by default), which writes `turns.pkl`;
- `signs.py`, `joint.py` and `kept.py` for the signs;
- `foresaw.py`, `passcmp.py` and `earlier.py` for the search.

The last three read `sur38/rows.csv` and `sur38pass/rows.csv`, written by:

```sh
ice-and-fire-review codingame-surprise --data DATA/ice-and-fire --me Tarleya \
  --judge JUDGE --release ice-and-fire-v038 --jobs 4 --out sur38
ice-and-fire-review codingame-surprise --data DATA/ice-and-fire --me Tarleya \
  --judge JUDGE --release ice-and-fire-v038 --jobs 4 --pass --out sur38pass
```

`JUDGE` is `target/release/ice-and-fire-bot-plan` built with `--features analysis` at the tag `ice-and-fire-v038`. `codingame-surprise` judges v038's 197 games in the data (its 177 test games and 20 replays of ranking games); the scripts use the test games.
