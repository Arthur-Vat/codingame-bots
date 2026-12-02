# How our opening approaches the first contact, against alternatives on the same maps

Asked by the owner on 2026-11-30: "In the early game I notice that sometimes we do not exactly rush the most important cells (to ensure we have the best position: it could be checked the territory share / by using the most appropriate metrics). Also sometimes I notice that we could have several options to approach before contact and we do not always pick the best one." He chose to compare several openings on the same maps, to study first and then propose.

Written by Claude from `ice-and-fire-v037`'s 168 ranking games on CodinGame (submission 41852465, fetched with `scripts/codingame.sh fetch`) and from self-play in our arena. The tools are `ice-and-fire-review codingame-approach`, `opening-proxy` and `opening-study`, on the branch `claude/ice-and-fire-approach-tool` (not on `main`: they build on E130's symmetric opening and land with it; `claude/archive` keeps them if that branch is archived, ADR 0065). The one-off checks below (the opponent passing, the measures at game turn 7 by alternative) are scratch work of the session, not committed.

**In short:** our opening is the best of the 35 openings we compared:
- in self-play, the four weight-set alternatives we played (sets 1, 8 and 12, set 12 with and without symmetric ties) lost 126 to 191 Elo against it, and symmetric ties were level;
- without an opponent, it takes the most land and reach on every map as red;
- it is as far from the best alternative in our wins as in our losses.

A replay of the opponent's recorded moves cannot judge how the sides meet: once our opening changes, the opponent's moves no longer fit it. That replay is what first made portfolio set 12 look better as blue. On the same map, the opening with more units, cells and reach at the handover wins about two times in three. Our opening already trains the most units. The openings that kept fewer had built the mine next to the HQ before game turn 7. No experiment followed; the owner chose to study the first contact next (2026-11-30).

## The alternatives

The opening of `bots/plan` (a beam over 9 game turns of our side alone, `Planner::Solo`), with symmetric tie-breaks (E130) or without (as v037 plays). Also the 16 weight sets of the opening's portfolio (`opening/src/portfolio.rs`), each played every turn with the payback rule, with symmetric ties and without. The approach measures are those that told the result in v037's games, ours minus the opponent's:
- `reach`: steps from our land to the enemy HQ;
- `exposed30`: cells the opponent could take or cut off with 30 gold;
- `inner_units`: units with no enemy cell within 2 steps;
- `frontier_units`: units on the front;
- `cells`.

## The replay of v037's games

`codingame-approach` plays each alternative for our side on each of the 166 games' maps (2 left out). The opponent replays its recorded commands, and the sides are compared at the start of our ply of the turn where the real game's middle game began (7 to 9). Ranks are out of 35; the score is the mean of the five measures' z-scores.

| Our real opening | Median rank | Best on the map | Gap to the best (score) |
| --- | ---: | ---: | ---: |
| All games | 3 | 39% | 0.45 |
| As red | 1 | 74% | 0.10 |
| As blue | 9 | 5% | 0.79 |
| Won | 3 | 39% | 0.45 |
| Lost | 3 | 37% | 0.47 |
| Against zasmu | 2 | 44% | 0.37 |

As blue, set 12 scored better than the bot's opening on 41 of the 45 maps compared at game turn 7. With the opponent passing instead, it scored better on only 17 maps and worse on 9. At game turn 8 it was better on 2 maps and worse on 31. As red, the bot's opening beat every set on every map, with the opponent passing and with it replayed, at game turn 7. The gap as blue comes from the replay itself: at game turn 7, red's last move is often the first contact, aimed at our real units, which an alternative is not on. The bot's opening, replayed, matched v037's real moves at game turn 7 on 69 of 71 maps.

Blue starts with 2 cells, its HQ and (11, 10) (`RULES.md`, "Start of the game"). So the same opening ends its sixth turn with more cells as blue than as red on the same map.

## Self-play

`opening-proxy` runs v037 as a child process and answers for it until the bot's handover (game turn 7, or the middle game's start, as `bots/plan` decides): with the alternative's commands, or the child's for `pass`. v037 plays the rest of the game; its opponent is v037. 150 seat-swapped pairs, seed 7, time scale 2: the same maps and seats for every alternative.

| Opening, then v037 | Win rate | Elo against v037 [95%] | Same map and seat: won where `pass` lost / the reverse |
| --- | ---: | ---: | ---: |
| `pass` (v037 itself) | 48.0% | −14 [−43, +15] | |
| v037's opening, replayed by the proxy | 50.3% | +2 [−30, +35] | 54 / 47 |
| symmetric ties | 47.3% | −19 [−55, +18] | 59 / 61 |
| set 12 | 32.7% | −126 [−170, −85] | 50 / 96 |
| set 8, symmetric | 30.3% | −144 [−196, −99] | 46 / 99 |
| set 1, symmetric | 30.3% | −144 [−187, −105] | 40 / 93 |
| set 12, symmetric | 25.0% | −191 [−239, −148] | 36 / 105 |

Set 12, the replay's best as blue, lost as blue too (30 won where `pass` lost, 34 the reverse).

Within a map and seat, the games of the alternatives were compared in pairs with different results. The game with the better measure at the handover was the one won in:

| Measure | Pairs | Better one won |
| --- | ---: | ---: |
| `inner_units` | 1,527 | 69% |
| `cells` | 1,673 | 67% |
| `reach` | 1,532 | 65% |
| `frontier_units` | 193 | 58% |
| `exposed30` | 891 | 49% |

These pairs mostly set our opening against the weight sets. The average differences from `pass`, at the start of the alternative's ply of game turn 7, on the same map and seat:

| Alternative | Seat | Active cells | Units | Gold | Mines |
| --- | --- | ---: | ---: | ---: | ---: |
| symmetric ties | red / blue | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| set 12 | red | −1.5 | −1.0 | −1.7 | +1.0 |
| set 12 | blue | 0 | +0.3 | −5.3 | 0 |
| set 1, symmetric | red | −1.5 | −1.1 | −0.8 | +1.0 |
| set 8, symmetric | red | −1.1 | −0.8 | −1.8 | +0.8 |

`pass` holds 18 active cells and 4.3 units at that point and has built no mine. As red, the sets build the mine next to the HQ before game turn 7, with one unit and 1.5 cells fewer. They lose most of those games, as E130's early HQ-spot weight lost (−15.5 Elo) where a later one was level (+3.3). A term for units kept back in our opening's objective (a first proposal numbered E132, dropped before any run; the number went to [E132](../../journal/E132-early-weights.md), early weights) would have little to add.

## What follows

The opening is not where our early losses start. Of v037's 52 losses, 20 were decided at the first contact, by game turn 12, 13 of them as blue (`2026-11-30-lost-games.md`). The search plays those turns: the next study.
