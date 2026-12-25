---
id: E219
date: 2026-12-24
pull_request: "#520"
parent: ice-and-fire-v047
hypothesis: "A network that learns which side won, not only what a short search scores, judges the first turns better; and a search that does the same work in less time, and does not try again what just lost, looks at more plans in its turn: together they beat `ice-and-fire-v047`."
short: "A network that also learns who won, in a search that wastes less time, beats `ice-and-fire-v047`"
change: "The network's weights: on the positions played up to turn 12, the fit weighs the game's result 3 and the search's score 0.2; elsewhere it learns the score alone, as before. The network, the engine and the cut search do the same work in 23% fewer instructions, the network's sums in a fixed point half as fine."
release: ice-and-fire-v048
sprt: accepted
elo: +51.6 [+29.1, +74.6]
pairs: 400
full_time: +51.6 [+29.1, +74.6]
screening: "+47.6 [+36.2, +59.1] over 1,600 pairs, then +52.9 [+47.8, +58.0] over 8,000"
decision: promoted
cg_rank: "Legend, 3rd of 105 (3rd of 957 overall), score 34.98 (leader 37.43), ranking ended 2026-12-24: submitted through the API on the owner's approval (submission 42092663, SHA-256 e6e190bbdce27da165222e6045e86ef0422951c3fe707099a25013abe21fffb2); 114 of its 160 ranking games won, 7 of 18 against zasmu"
---

## Why

The network of [E218](E218-learned-evaluation.md) learned the scores of a
search of 250 tries. In the first turns that search is itself a poor judge: it
sees two half-turns ahead, and the games are decided later. Against Yizhi1026,
who joined CodinGame's top on 2026-12-24, v047 won 7 of 24 games: level at
turn 5, 41% at turn 6 in playouts from the real positions, 26% at turn 8.
No move of either side at turns 6 to 8 was measurably better than v047's own
choice (48 games, differences of 1 to 5 points, each interval including 0),
so the loss is not one bad move that a rule could forbid.

## The network that learns who won

Same network as E218, on its positions (20 generating jobs) and those of 30 more
jobs (runs 51490638060 and 51509338102). The fit
minimises the error on the search's score, and on some positions the error on
the result. Each fit played v047's network in one process at equal tries, 500
pairs a match at 300 tries a turn (seeds 9101 and 55021):

| Fit | Weight of the result, of the score | Up to turn | Elo [95%] |
|---|---|---|---|
| g0 | 1, 0.5 | 10 | −13.9 [−34.1, +6.2] |
| g1 | 3, 0 | 10 | +30.7, +15.3 |
| **g2** | 3, 0.2 | 12 | +33.5 [+14.2, +52.9], +48.3 [+27.9, +68.9] |
| g3 | 1, 1 | all | +14.6 [−6.1, +35.4] |
| g4: g1 with 4 outputs by turn and a second activation | 3, 0 | 10 | +32.8 [+13.4, +52.3], +12.5 [−7.9, +33.1] |
| g5: the same form, almost no weight on the result | 0.001, 1 | 10 | −13.2 [−33.1, +6.6], −7.6 [−27.8, +12.5] |

So the gain comes from the results, not from more positions nor from another
form: g5 has both and gains nothing. In E218 the results alone lost 322.7 Elo, on
0.5 million positions and over the whole game. What changed is the number of
games, and the search's scores kept for the search's own leaves and the later turns.

## The search in less time

- the network's tables take a quarter of the memory, and its sums a fixed point
  half as fine (1 is 256, not 512), which gives back the room that E218 found
  short and moves some scores by up to 10 points: +9.8 [-1.3, +20.9] over
  1,600 pairs (`tab`, run 51524173492);
- first round, in the network (its loops by vectors, the first layer's updates in
  registers): 773.55 to 646.99 million instructions (-16.4%); with the tables,
  +5.0 [-6.2, +16.2] over 1,600 pairs (run 51539642150);
- second round, outside it (the cut search, the incomes, the flood): to
  597.94 million (-7.6%).

Both rounds keep the choices on 966 positions, at 600 and at 2,000 tries.

## Screening and judgement

At CodinGame's limits over `ice-and-fire-v047`, 1,600 pairs each (run 51546697259):

| Variant | Elo [95%] |
|---|---|
| now: the search in less time, v047's network | +18.3 [+7.1, +29.4] |
| **g2: the same, with the network g2** | +47.6 [+36.2, +59.1] |
| g2sl0: g2, and the reply search tries last what it lost with before | +34.6 [+23.3, +46.1] |
| g2rbsl0: g2sl0, and no action that lost is tried again in a climb | −42.3 [−53.8, −31.0] |

Then g2 alone, chosen before the run, on maps of its own (run 51554156222, ADR
0073): **+52.9 [+47.8, +58.0]** over 8,000 pairs, no fault on either side.

Against the release before (run 51750871815, on 2026-12-25, 4,000 pairs each on the same
maps; reported, it judges nothing): g2 +120.7 [+113.2, +128.2] over v046, v047 +51.2
[+43.9, +58.5]. The gain shows there too. One timeout each, none for v046.

## SPRT

On #520 at `a8cfaf5`, run 51570027721: accepted.

```
Candidate: ice-and-fire-v048. Baseline: ice-and-fire-v047.
Smoke test: 200 wins of 200 games against ice-and-fire-random, no fault.
SPRT against ice-and-fire-v047, in blocks of 20 pairs shared between 8 runners:
ice-and-fire-v048 vs ice-and-fire-v047: 800 games, 400 complete pairs
  ice-and-fire-v048: 459 wins, 0 draws, 341 losses (score 57.4%)
  Elo of ice-and-fire-v048 over ice-and-fire-v047: +51.6 [+29.1, +74.6] (95%, from pairs)
  pairs by ice-and-fire-v048's points (0, 1/2, 1, 3/2, 2): [60, 0, 221, 0, 119]
  ice-and-fire-v048 faults: 0 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v047 faults: 0 timeouts, 0 crashes, 0 invalid answers
  slowest answer: ice-and-fire-v048 994.6 ms, ice-and-fire-v047 1013.4 ms
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 3.60 (bounds -2.94, 2.94) after 400 pairs
Verdict: ACCEPTED: ice-and-fire-v048 is stronger than ice-and-fire-v047
```

## On CodinGame

Two test games before the submission: it compiled, without a timeout; it won
against the default bot and lost to zasmu. Submitted on 2026-12-24 as 42092663,
in the place of v046 (3rd in Legend, 35.09 when it was replaced).

## What lost or gained nothing clear

- Twenty of the search's settings, each over 1,000 to 1,600 pairs: the best was
  +12.8 [+1.6, +24.1] on a base at +9.8 (runs 51501722564, 51524173492,
  51534629530). The best of twenty is expected to look good by chance.
- Other forms of the network (wider, deeper, buckets by turn, a second
  activation): no better at the same time.
- A small layer that sees each cell with its 8 neighbours, before the first
  layer: r² 0.257 against 0.259 without it, in short fits (3,000 steps on
  6.7 million positions).
  What a slow image network adds comes with its depth: r² 0.214, 0.233 and
  0.256 with 1, 2 and 4 layers (one fit each, 2,800 to 3,000 steps of 512
  positions). So it sees what spans several cells, not local shapes, which
  speaks for giving such facts as inputs.
- Targets blended with the scores of the turns that follow (weight 0.8 a turn): no
  better than the results alone at turns 6 to 9, in short fits.
