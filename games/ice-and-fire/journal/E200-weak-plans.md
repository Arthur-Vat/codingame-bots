---
id: E200
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v046
hypothesis: With v046's turns bound by the time rather than by the cap of climbs, leaving unsearched the opponent's replies to a new plan that already scores below the best searched plan frees time for more climbs, and beats `ice-and-fire-v046`.
change: `SKIP_WEAK`, a margin in points: a new plan whose score against the memory is no more than the best final score of the plans whose replies were searched, less the margin, keeps its replies unsearched and its first action is banned, as after a climb that learns nothing; the plan played still has its replies searched (E027). `None` in v046.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

The owner (2026-12-19) asked for speed-ups that need not be exact, within
the campaign that stacks gains until an SPRT shows +40 Elo. E199's candidate
`ice-and-fire-v046` climbs until its time runs out in most turns (E199), so
any work saved buys more climbs. In E197's profile of v045, the opponent's
reply searches after each climb were 32% of the work. A plan that already
scores below the best plan whose replies were searched, against the replies
remembered so far, cannot become the best once its own replies are added
(they can only lower its score), unless the memory changes; the final choice
still searches the replies of the plan it would play (E027's check), so
skipping them for such plans changes which replies the memory learns, not
the rule that the plan played was checked.

## Measure

Instructions on 40 positions of the speed bank at 600 tries (callgrind), and
the answers that differ from v046's:

| Margin | Instructions | Answers that differ |
|---|---:|---:|
| none (v046) | 2,404.7 M | |
| 0 | 1,830.3 M (−23.9%) | 26 of 40 |
| 30 | 2,178.5 M (−9.4%) | 16 of 40 |
| 100 | 2,337.2 M (−2.8%) | 9 of 40 |
