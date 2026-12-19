# v037's losses at the first contact and its collapses: what the search saw

The owner chose (2026-11-30) to study v037's losses decided at the first contact ("Drop E132; study first contact"), then those that collapsed from a level position into one large cut ("Drop E132; study collapses"), then to check offline whether a sign of the cut's setup could tell our search when to model it ("Offline check of a setup signal"), and to record the three ("Record the studies, no E133").

Written by Claude from `ice-and-fire-v037`'s 168 ranking games on CodinGame (submission 41852465; 167 replayed by our engine), classed in [2026-11-30-lost-games.md](2026-11-30-lost-games.md): class A, the first contact lost by game turn 12 (20 losses, 13 as blue), and class B, a collapse from level or ahead to one large cut (12 losses). The positions were judged with `ice-and-fire-review codingame-surprise` and `codingame-judge`, with v037's own search (its tag built with `--features analysis`). The teacher is that search with 10 times the tries, caps and reply cuts (E117's `tk10`). The scripts that read the tables, and a scratch command that replays a reply on another plan, are scratch work of the session, not committed.

**In short:**
- **The first contact (class A).** The losses fall behind in land from game turn 7, before any cut, and the search sees it coming: it expects −27 at turns 7 to 9 where our wins expect +33. 10 times the search hardly changes its plans' value (median gain 0). E132 then fitted the evaluation's weights on these turns, and every step towards the fit lost ([E132](../../journal/E132-early-weights.md)).
- **The collapses (class B).** The opponent sets the cut up one turn ahead and plays it the first turn it can pay for it, spending a median 91% of its gold, a level-3 training in 9 of 11. Our search modeled the real reply in none of the 12, and its cut finder found a cut of that size in none of 11. At that last turn, 10 times the search finds a much better plan in 4 of the 5 games where the plans compare, and avoids the cut fully or partly in 6 of 11.
- **The setup signal.** A sign of the setup (the opponent saved its gold, built a tower, can afford a large wall) does not tell the dangerous turns from the others: at best a large cut follows a third of its firings, and it fires on about 10% of our moves, where E125 broke even modeling walls.
- Neither kind of loss has a single cause that a change of the search's model or weights fixes; both come after a slide in land, income and mines against the strongest players.

## The first contact (class A)

The 20 class-A losses against, as controls, the 113 won games whose first contact came by game turn 9 (58 as blue, 55 as red). Means at the end of our ply; the lead is ours less the opponent's; the AUC is the chance that a control has the larger value (0.5: no difference).

| Measure | Turn 7 | Turn 8 | Turn 9 | Turn 10 | Turn 11 | Turn 12 |
| --- | --- | --- | --- | --- | --- | --- |
| Cells lead, losses / wins (AUC) | 1.6 / 2.7 (0.72) | 0.8 / 3.1 (0.78) | 0.2 / 4.4 (0.77) | −2.4 / 6.5 (0.83) | −4.4 / 8.0 (0.90) | −15.4 / 11.2 (1.00) |
| Income lead | 1.7 / 2.4 (0.62) | 0.5 / 2.8 (0.72) | −0.1 / 3.7 (0.77) | −1.8 / 5.1 (0.75) | −3.4 / 5.2 (0.70) | −4.0 / 8.6 (0.73) |
| Units lead | 0.0 / 0.5 (0.66) | 0.5 / 0.8 (0.58) | 0.6 / 1.2 (0.57) | −0.4 / 1.7 (0.71) | −0.8 / 1.8 (0.75) | −4.5 / 2.5 (0.91) |
| Towers lead | 0.2 / 0.1 (0.45) | 0.1 / 0.2 (0.54) | 0.5 / 0.2 (0.42) | 1.0 / 0.3 (0.31) | 1.2 / 0.4 (0.32) | 0.9 / 0.5 (0.42) |
| Cells lost to cuts | 0.0 / 0.0 | 0.0 / 0.2 | 1.2 / 0.4 | 2.4 / 0.7 | 3.5 / 1.2 | 5.7 / 1.1 |

The cells lead parts first, before any cut; the large cut comes at game turns 11 and 12. The losses hold more towers. Class A is defined by an early turning point, so turns 9 to 12 differ partly by construction, and the controls hardly meet zasmu (5 of 113 games, against 7 of 20).

**Foreseen.** `codingame-surprise` on our plies of game turns 7 to 12 (normal plies, without the HQ half-win term):

| Turns | Group | Plies | Expected (mean) | After the real reply | Large misses (−50 or worse) |
| --- | --- | ---: | ---: | ---: | ---: |
| 7 to 9 | losses | 49 | −27 | −14 | 1 (2.0%) |
| 7 to 9 | wins | 242 | +33 | +52 | 2 (0.8%) |
| 10 to 12 | losses | 53 | −131 | −116 | 4 (7.5%) |
| 10 to 12 | wins | 331 | +146 | +175 | 5 (1.5%) |

5 of the 20 losses have a large miss, each at the ply just before the turning point: a reply the search did not model, mostly level-1 trainings after moves (a level-3 training in one of the five), removing 6 to 30 cells and 20 to 110 of our units' value.

**Depth.** The teacher plays another plan in 47% of the losses' plies and 46% of the wins', but scores it a mean +12.8 better in the losses (median 0) and +4.4 in the wins. The gain sits at the two plies before the turning point (+15 and +34); 4 games have a ply where the teacher is 53 to 243 better. v037 itself at a fixed 600 tries repeats its own played plan in only 63% to 70% of the plies, so part of the teacher's difference is the search's own noise.

**zasmu at its first contact** (its 291 games against our releases with a winner, mostly test games as blue): its cells match our won games' (37.1 against 36.4 at game turn 10, as blue), with more mines (1.6 against 0.9 at turn 10; 2.4 against 1.7 at turn 12) and more level-2 and level-3 units (1.3 against 0.5 at turn 12), fewer level-1 trainings (0.3 against 0.8 a turn as blue), and as many towers as our wins.

In 11 of the 20 losses neither the teacher nor the reply model changes anything before the turning point: the evaluation sees the position is worse and has no better plan. E132 fitted the evaluation's weights on the outcomes of positions of game turns 7 to 12 (more weight to land, income, mines and idle units, less to towers, the shape and the goal): it predicted the outcome better and lost 17 to 37 Elo against its control.

## The collapses (class B)

The decisive ply is the opponent's cut (game turns 13 to 19, and 22 and 27 for two HQ threats); d−1 is our ply before it. 931192513 ends on an HQ threat with no cut, so the cut's figures are over 11 games.

| | Median (range) |
| --- | --- |
| Cells taken or cut off (R) | 30 (15 to 50) |
| The opponent's gold spent on it, of its gold | 91% (70% to 99%) |
| Its cost | 70 (25 to 260) |
| With a level-3 training | 9 of 11 |
| From trainings alone / moves needed first | 6 / 5 |

**Set up one turn ahead.** On the 3 opponent plies before the cut, a cut of R cells was never available, even with 600 gold. After the opponent's ply d−2 it was: on a pass at d−1, the cut its gold could pay was 75% of R or more in 10 of 11 games. Ply d−2 built a tower in 7 of 11, trained nothing in 6, and moved 1 to 6 units.

**Our view at d−1.** The search expected −139 or worse in 10 of 12 (it saw a bad position), with a surprise of −50 or worse in 5 of 12, 2 of them scored survivable. The real reply was among the modeled ones in none of the 12, and the search's cut finder (5 trainings, the 3 best) found R cells in none of 11; the reason, by game: moves first (5), a cut only the wider finder finds (2), neither (4).

**Depth at d−1.**

| Ply | Teacher plays another line | Comparable plies | Mean gain | Median | Gain 50 or more |
| --- | ---: | ---: | ---: | ---: | ---: |
| d−1 | 10 | 5 | 151.6 | 215 | 4 |
| d−3 | 9 | 10 | 18.5 | 6.5 | 2 |
| d−5 | 10 | 12 | 43.4 | 5 | 1 |
| d−7 | 9 | 12 | 15.5 | 3 | 2 |

(Plies where a score holds the HQ half-win term are not comparable.) After the teacher's plan at d−1, the cut the opponent could pay is clearly smaller in 3 of 11 games and partly in 3; in 4 every plan still leaves the HQ threat. Earlier plies change little.

**Before.** Against our won games, the 12 are already behind at d−7; at d−3, 11 of 12 have fewer mines (−1.4) and 10 of 12 fewer level-1 units. Towers, gold kept and the front's line ends are level. Among 68 of our plies with a cut of 8 or more open to the opponent (the finder's) at game turns 13 to 18, a cut followed in 49%; what tells the plies with no cut from the collapses is our lead (+55 against −63), not gold kept, towers or the opponent's gold.

## The setup signal, checked offline

`codingame-surprise`'s rows of the 164 games with a judged ply (2,101 of our plies from game turn 8; 87 real replies took or cut off 15 cells or more). Each signal is measured at the start of the opponent's reply to our ply: the wall finder's best wall with the opponent's gold then ([`wall.rs`](../../review/src/wall.rs), after one move of any unit), our active cells then (those left after the reply plus those it removed), and the opponent's previous ply: its gold spent, of its gold at that ply's start, and whether it built a tower.

| Signal | Fires on our plies | Large cuts caught | A large cut follows |
| --- | ---: | ---: | ---: |
| Wall, one move, 15 cells or more | 15.1% | 85 of 87 | 27% |
| Wall of 15 or more, and the opponent spent at most 25% of its gold at its previous ply | 11.6% | 49 | 20% |
| Wall of 15 or more, and it built a tower at its previous ply | 3.9% | 17 | 21% |
| Wall of 15 or more, saved and a tower, as in the collapses | 2.8% | 5 | 8% |
| Wall of 15 or more, and 40% or more of our cells | 12.0% | 81 | 32% |
| Wall of 20 or more, and 40% or more of our cells | 9.6% | 67 | 33% |
| The wide finder (8 trainings, 20 kept), 15 or more | 8.5% | 55 | 31% |
| The opponent saved its gold, alone | 27.4% | 49 | 9% |

Saving gold and building a tower, the setup seen in the collapses, are common turns: they lower what a signal catches without making it more likely. No signal is both rare and likely. E125 modeled walls on every turn and found that, changing the plan in about 30% of ordinary turns, they cost what they saved ([E125](../../journal/E125-all-in-walls.md)); a third of firings followed by a cut is not enough to change that. The owner chose (2026-11-30) to record this and not to screen it.

## What follows

- The search's tactical gaps (replies it does not model) decide about a quarter of the early losses and 5 of the 12 collapses; modeling more threats has never paid: E125 broke even, E064's cuts after moves and E131's finder fixes lost 13 to 21 Elo.
- The common thread of the three loss studies is a slide in land, income and mines before the decisive moment, against the strongest players; the evaluation already sees it.
