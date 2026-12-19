# Deeper cuts as a veto, and replies weighted by how likely they are

Asked by the owner on 2026-12-13 and 2026-12-14: whether the search could use its spare time for deeper cuts ("since we miss things in the search but still have some time"), and whether the replies a plan is scored against could be weighted by how likely they are. Written by Claude from three offline measures on the CodinGame games of `ice-and-fire-v041` (2,681 games, 1 unusable; 92% of our plies against zasmu), judged by v042's search. Measures of games are observations: a difference between two groups of plies says what goes with what, not what causes it.

**In short:**

- **Cuts the search's finder sees are often played; cuts only a wider finder sees rarely are.** At game turns 10 to 15, a cut of 10 or more cells that the search's finder sees (chains of up to 5 trainings, its 3 best) is played 48 to 66% of the time; one only a wider finder sees (8 trainings, 20 best) 14 to 27%, and 3 to 6% after turn 15 (section 1).
- **A veto by a deeper cut finder does not pick out real danger.** Where a veto would switch to a near-equal plan that avoids a large cut only the wider finder sees, that cut came as often as where it would not switch (16% against 15% at game turns 10 to 15), and less often at 16 to 20 (3% against 7%). At best it trades about 6 points of the search's score for about 6 points of expected damage avoided (section 2).
- **A soft worst case predicts the damage of real replies better than the worst case or the mean.** Weighting each modeled reply by `exp(-(value - worst) / tau)`, with `tau` about 30 at game turns 8 to 12, 100 at 13 to 16 and 300 after, gives the lowest error on held-out games; weights by kind of reply do about as well and are unstable (section 3). E154 screens it as the tie-break among near ties.

## How it was measured

On the study branch `claude/ice-and-fire-veto-study` (kept as is, not for merging), the plan bot's analysis build has a mode `veto`. On each position of a bank with the move played (and the opponent's reply), it runs the search as `judge` does (no deadline, 3,000 tries, the opening over) and prints:

- `veto`: the played plan's score and the scored plans within 60 points of the best (6 at most), each with the most cells a cut of the opponent's next turn removes, by the search's cut finder and by the wider one, and the time the wider finder took;
- `veto --kinds`: the evaluation after the opponent's real reply and after no reply, and each reply the search models for the played plan (its final memory and the plan's own replies), with its kind (the chain to our HQ, cuts 1 to 3, the greedy turn, the opponent's climb) and whether it came from the memory.

The banks are those `ice-and-fire-review codingame-surprise` writes for its judge (the review was run with a stand-in judge that keeps them). v042's search chose the move played in 68% of the positions of game turns 10 to 20. Plies where a value holds the evaluation's HQ term (a threat on an HQ) are left out, as in the surprise study.

## 1. Which cuts are played

Of our plies at game turns 10 to 20, after the move played ([E152](../../journal/E152-near-ties.md)'s study, from `rows.csv` of `codingame-surprise`):

- a cut of 10 or more cells that the search's finder sees is played 48 to 66% of the time at game turns 10 to 15, 24% at 16 to 20;
- one only the wider finder sees is played 14 to 27% of the time at 10 to 15, 3 to 6% after;
- of the large cuts that do happen, the wider finder alone sees 13 to 17%; 22 to 41% are seen by neither, and about half need unit moves first, which no finder of trainings reaches;
- at turns 10 to 20, 944 large cuts were seen and played, the search expecting about the damage it took; 775 were missed, a surprise of about 43 points.

So more time for longer chains of trainings reaches few real misses, and adds threats that rarely come: at full weight in the worst case they make the search timid, as E064, E125 and E131 found.

## 2. A veto by a deeper cut finder

23,548 positions at game turns 10 to 20. A veto would switch from the plan played to another plan within a margin of its score when the plan played allows a cut of at least T cells and the other at least D fewer. For cuts only the wider finder sees (the search's finder sees fewer than T), T 10, margin 30 and D 5:

| Game turns | Moves at risk | Veto would switch | Cut came, where it switches | Cut came, at risk without a switch | Score given up (median) | Cells avoided (mean) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 10–15 | 692 | 189 (27%) | 16% | 15% | 6 points | 9.2 |
| 16–20 | 1,345 | 297 (22%) | 3.4% | 7.2% | 2 points | 10.4 |

T of 8 or 15 and margins of 15 or 60 tell the same: where the veto would switch, the cut comes about as often as elsewhere. With an active cell worth 4 points, 16% of 9 cells is about 6 points avoided, against about 6 points given up, if the opponent found nothing as bad against the other plan, which these games cannot tell. The wider finder on 7 plans took a median of 0.1 ms here, 3.9 ms at the 99th percentile and 23 ms at most (about 1.7 times more on CodinGame): affordable in most turns, a timeout risk in the rare worst ones.

## 3. Replies weighted by how likely they are

32,753 positions at game turns 8 to 30. Each rule predicts the damage of the real reply (the evaluation after it, less the evaluation after no reply) from the replies modeled for the move played; rules were fitted on the games of even rank and judged on the others. Mean absolute error, in the evaluation's units, and the correlation:

| Game turns | Moves (test) | Worst case | Mean (v042) | Soft worst case | Weights by kind |
| --- | ---: | ---: | ---: | ---: | ---: |
| 8–12 | 6,144 | 25.4 (+0.74) | 29.4 (+0.63) | **20.7** (+0.73), τ 30 | 21.9 (+0.72) |
| 13–16 | 4,532 | 53.0 (+0.68) | 47.0 (+0.61) | **40.0** (+0.68), τ 100 | 43.7 (+0.65) |
| 17–20 | 3,016 | 76.9 (+0.63) | 50.7 (+0.58) | **48.9** (+0.65), τ 300 | 49.7 (+0.61) |
| 21–30 | 2,575 | 89.8 (+0.58) | 54.9 (+0.55) | 53.9 (+0.62), τ 300 | **53.3** (+0.57) |

- Early in the game the real reply is close to the worst modeled; later it is closer to an average, and the fitted `tau` grows accordingly.
- The weights by kind (one per kind and source, fitted by a coarse search) put most weight on the opponent's climb found for the plan itself at game turns 8 to 16, about 8 times the others, and zero on several kinds; they are not stable enough to use as fitted.
- Of the 403,000 replies modeled, 187,000 are opponent's climbs from the memory, found for other plans.
- These errors compare positions, not the plans of one position, which is what a tie-break among near ties ranks; only the plan played has a real reply. The mean has the lowest correlation here, yet won as a tie-break in E152. The table says what is worth a screening, not what will win.

## What follows

- A veto by deeper cuts, as measured, is not worth an experiment; deeper cuts would need a way to tell which threats come, which these games do not give.
- [E154](../../journal/E154-soft-worst.md) screens the soft worst case, and the climb's weight, as the tie-break among near ties.
