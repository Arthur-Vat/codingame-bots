---
id: E186
date: 2026-12-19
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: A designed experiment that moves all of the evaluation's weights at once, separately before and after game turn 16, measures each weight's effect on game results more precisely than one-at-a-time screenings, and the weights moved along the measured effects beat `ice-and-fire-v044`.
short: "A designed experiment that moves all of the evaluation's weights at once, separately before and after game turn 16, measures each weight's effect on game results more precisely than one-at-a-time screenings, and the weights moved along the measured effects beat `ice-and-fire-v044`"
change: Each run of the design sets `WEIGHTS` (positions of game turn 16 and later) and E176's `PHASE_WEIGHTS` (game turns 5 to 15; the search plays from game turn 7) to v044's weights times 1.2 or 0.8, term by term.
release: none
sprt: not run: a screening design
elo: pending
pairs: pending
full_time: pending
screening: "a screening design; its step `T10` was screened again in E189 and adds nothing on top of `loi`"
decision: dropped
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

## Results of the design

Runs [50471013650](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50471013650) (controls),
[50471665308](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50471665308),
[50472110157](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50472110157),
[50472544393](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50472544393),
[50472982376](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50472982376),
[50473782688](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50473782688),
[50473860681](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50473860681),
[50474708370](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50474708370) and
[50475166386](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50475166386): 400 pairs a run,
seed 186, no faults on either side.

Elo over `ice-and-fire-v044` of each run (d01 has every weight at +20%, d33 every weight at
−20%; the commits `E186 design run dNN` on this branch hold each run's weights):

| Runs | +0 | +1 | +2 | +3 | +4 | +5 | +6 | +7 |
|---|---|---|---|---|---|---|---|---|
| d01–d08 | +6.9 | +5.2 | −6.1 | −72.2 | −37.5 | −10.4 | −17.4 | −58.7 |
| d09–d16 | −34.9 | −33.1 | −66.8 | −142.1 | −15.6 | −68.6 | −31.4 | −65.9 |
| d17–d24 | +1.7 | −25.2 | −26.1 | −47.2 | −35.7 | −14.8 | −8.7 | −76.8 |
| d25–d32 | −44.5 | −35.7 | −103.7 | −164.1 | −65.0 | −49.8 | −75.9 | −48.1 |
| d33–d40 | +1.7 | +1.7 | −17.4 | −85.0 | −62.3 | −30.5 | −19.1 | −27.0 |
| d41–d48 | −65.9 | −49.8 | −100.0 | −59.6 | −113.3 | −32.2 | −48.1 | −65.0 |
| d49–d56 | −8.7 | +5.2 | −2.6 | −56.1 | +15.6 | −17.4 | −21.7 | −24.4 |
| d57–d64 | −72.2 | −57.9 | −10.4 | −73.2 | −88.7 | −37.5 | −29.6 | −39.3 |

The controls scored +2.6 and −9.6. The 64 runs average −43.1 Elo, with a spread (standard
deviation 35.7) far above a run's noise (about 11): moving every weight by a fifth costs
much, and the weights act on each other. Scaling every weight alike (d01, d33) costs nothing.

Main effects (the mean Elo of a factor's high runs less that of its low runs, over the
whole fold-over, where they are clear of the two-factor interactions; standard error 2.8 from
the runs' noise; `L` game turns 16 and later, `E` game turns 5 to 15):

| Term | `E` effect | `L` effect |
|---|---|---|
| gold | +15.9 | +10.7 |
| 3 × income | +13.2 | +15.2 |
| 4 × active cells | +9.3 | +0.8 |
| units | −2.6 | −3.1 |
| towers | −1.4 | −1.8 |
| pressure | −0.7 | +4.1 |
| standing | −1.9 | −1.8 |
| debt | −6.6 | +0.9 |
| shape | −9.8 | −7.0 |
| strong units | −2.6 | −12.4 |
| idle units | −8.2 | −5.3 |
| threatened cells | +7.3 | +7.5 |
| mines | +2.7 | −0.7 |
| wall | −1.5 | −9.5 |

Gold and income gain from a higher weight in both phases, active cells in turns 5 to 15; the
shape, the idle units, the strong units (from turn 16) and the wall (from turn 16) from a
lower one; threatened cells from a higher one. These effects are measured where the bot
loses 43 Elo on average, so they need not hold near v044: E180 found the gold weight at 110
(+34% in every turn) level with v044 on 1,600 pairs. The step towards them is tested on
fresh maps before anything else.

## The step towards the effects

Six candidates, each on fresh maps (run
[50478219270](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50478219270), 800 pairs
each against `ice-and-fire-v044`, no faults). `S` moves the 13 factors whose effect is beyond
two standard errors, `T` the five largest (gold in both phases, income in both phases, strong
units from turn 16), each by 10% or 20% of its weight in the direction of its effect; `P`
moves every factor in proportion to its effect, the largest by 10% or 20%. The commits
`E186 ascent candidate` on this branch hold the weights.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E186 | S10 | +6.1 [−7.7, +19.9] |
| E186 | S20 | −10.0 [−25.2, +5.2] |
| E186 | T10 | +21.7 [+7.1, +36.5] |
| E186 | T20 | −9.1 [−24.3, +6.0] |
| E186 | P10 | +1.3 [−13.8, +16.4] |
| E186 | P20 | +12.6 [−2.5, +27.8] |

T10 is the only interval clear of zero, but T20, the same direction twice as far, is below
v044, and the six disagree more than a smooth slope would. One screening of 800 pairs has
often given back half its gain or more on a second run (E180), so T10 is screened again in
E189's stack before anything is read into it.

Dropped: E189's stack screened the step `T10` again; it gained with E187's step (`tah`, +25.9 over 1,600 pairs) but added nothing once E188's and E190's steps were in (`tahloi` +41.9 against `loi` +58.1, 1,600 pairs each), so `ice-and-fire-v045` keeps v044's weights. The code stays reachable on `claude/archive` (ADR 0065).
