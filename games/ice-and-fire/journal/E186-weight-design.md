---
id: E186
date: 2026-12-19
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: A designed experiment that moves all of the evaluation's weights at once, separately before and after game turn 16, measures each weight's effect on game results more precisely than one-at-a-time screenings, and the weights moved along the measured effects beat `ice-and-fire-v044`.
change: Each run of the design sets `WEIGHTS` (positions of game turn 16 and later) and E176's `PHASE_WEIGHTS` (game turns 5 to 15; the search plays from game turn 7) to v044's weights times 1.2 or 0.8, term by term.
release: none
sprt: pending
elo: pending
pairs: pending
full_time: pending
decision: pending
cg_rank: not reported
---

## Why

The owner asked (2026-12-18) to iterate towards +40 Elo, thinking about other approaches and
working in parallel on GitHub's runners. v044's weights come from a fit on game outcomes
(E116: a quarter of the way to weights fitted on 4,798 games of v034 against itself), then
hand-picked changes screened one at a time: E172's unit weight at 75 (+9.6 twice), E180's
gold weight at 110 (+10.4), E176's weights of turns 5 to 15 (all within noise). A screening of
one variant at 800 pairs has a 95% interval of about ±13 Elo, larger than the effect of most
single weights, so one-at-a-time screenings rarely conclude.

A two-level factorial design changes every weight in every run, and estimates each weight's
effect from all runs at once: with 64 runs of 400 pairs, the difference between a weight's
high and low levels is measured with a standard error of about 2.5 Elo (each run's Elo has a
standard error of about 10 Elo at 400 pairs; the effect is the mean of 32 runs less the mean
of 32 others). The weights are tuned on game results, not on agreement with a teacher (E155,
E183: the teacher's choices are not reachable from the evaluation's terms).

## Design

- 28 factors: the weights of the 14 terms in use (gold, 3 × income, 4 × active cells, units,
  towers, pressure, standing, debt, shape, strong units, idle units, threatened cells, mines,
  wall; the goal, Voronoi and flank terms are off in v044), each twice: `L` for game turns 16
  and later (`WEIGHTS`), `E` for game turns 5 to 15 (`PHASE_WEIGHTS`, E176's switch).
- Two levels: v044's weight times 1.2 (`+1`) or 0.8 (`−1`), rounded.
- 64 runs: columns 1 to 28 of the 32 × 32 Sylvester Hadamard matrix, then the same 32 runs
  with every sign reversed (a fold-over). Each factor's main effect is then clear of the
  two-factor interactions (resolution IV); every pair of columns is orthogonal.
- Two controls at v044's weights.
- Each run plays 400 pairs against `ice-and-fire-v044` on one runner, on the same maps
  (seed 186), so that differences between runs are not differences between maps.

The design, the generator and the analysis are kept with this entry's results.

## Analysis

Each run's Elo (from its score) is regressed on its 28 levels by least squares. A factor's
effect is the mean Elo of its high runs less that of its low runs. The candidate moves each
factor whose effect is clear of noise (beyond about two standard errors) to the better
level, and keeps the others at v044's; it is then screened against v044 on fresh maps at
1,600 pairs, before any SPRT. The mean of the 64 runs against the controls' says how much the
weights' joint change costs (curvature), and so how far a step can go.
