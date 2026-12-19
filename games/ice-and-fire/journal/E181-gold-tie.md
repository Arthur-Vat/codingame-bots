---
id: E181
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v044
hypothesis: Among today's near ties, preferring the plan that keeps more gold picks the plan a search one turn deeper would choose more often, and beats `ice-and-fire-v044`.
change: E152's near-tie choice adds a bonus a piece of gold the plan keeps after our commands (`GOLD_TIE`: the width of the near ties and the bonus a gold).
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) for work at several levels on game turns 5 to 15, then to
iterate towards +40 Elo by stacking gains. An offline comparison of v044's one-turn
search with the deep teacher (E118: today's best plans re-ranked by a whole search of
our next turn, about 2 s a turn, never playable on CodinGame), on 900 positions of
ours from CodinGame games at game turns 7 to 15, with the teacher at 1 s:

- the teacher plays the same plan as v044 in 515 positions and another in 385;
- in 72 of those 385, v044's own final score rates the teacher's plan higher (a plan
  its search did not choose); in 14, v044 rates it as losing the HQ; in the 299 others
  (equal included) v044 rates it lower, by 10 points in the median and 28 or less in
  three quarters of them;
- in the 329 where the margin is 40 points or less, the teacher's plan spends 24.8 gold
  in the mean against v044's 26.5, and spends less in 88 positions, more in 51.

So the teacher's gain comes mostly from settling near ties another way, and it tends
to keep gold. E152 already breaks near ties (within 15 points) by the mean of the
worst replies, for +19.6 Elo. This experiment adds the gold kept to that mean, and
widens the near ties in some variants. Unlike E180 (the gold weight of the
evaluation), it changes only the choice among near ties, not the search.

## Variants

`GOLD_TIE = Some((width, per))`; all against v044, 800 pairs each, the run's own maps.

| Variant | Width (points) | Points a gold |
|---|---|---|
| t15k1 | 15 | 1 |
| t15k3 | 15 | 3 |
| t30k1 | 30 | 1 |
| t30k3 | 30 | 3 |
| t15g | 15 | 1,000 (the most gold first) |
| t30g | 30 | 1,000 |
