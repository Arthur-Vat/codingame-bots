---
id: E195
date: 2026-12-19
pull_request: "#498"
parent: ice-and-fire-v045
hypothesis: Around E189's candidate `loi`, the evaluation's weights for game turns 5 to 15 alone (E176's `PHASE_WEIGHTS`) have better values than the weights of the whole game, and a screening design over 15 of them at once finds which way each should move.
short: "Around E189's candidate `loi`, the evaluation's weights for game turns 5 to 15 alone (E176's `PHASE_WEIGHTS`) have better values than the weights of the whole game, and a screening design over 15 of them at once finds which way each should move"
change: None in the bot by itself; 32 design runs, each a commit of the branch with 15 of the 17 `PHASE_WEIGHTS` at their low or high level, from E189's candidate `loi` (`ice-and-fire-v045`).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "a screening design; changing the weights' balance lost (−66 on average over `ice-and-fire-v045`), scaling them all was even"
decision: dropped
cg_rank: none
---

## Why

The owner asked (2026-12-18) for work on game turns 5 to 15, and E176 gave these turns
weights of their own. Its six variants, one term moved at a time by 10 to 50%, all
landed within the noise of a 400-pair screening (−8.7 to +7.8). One term at a time cannot
see effects of about 5 to 10 Elo each, nor how they add up; a design of 32 runs measures 15
main effects at once with about a third of a single screening's noise each, clear of the
two-factor interactions (resolution IV). E188 and E190 found steps of about 50 Elo together
this way, on constants that one-at-a-time screenings had left in place.

## Change

On the branch `claude/ice-and-fire-e195-phase-design`, from E189's candidate. The design is
the 16-run Sylvester Hadamard matrix (columns 1 to 15) and its fold-over, 32 runs; each
weight at its low (−1) or high (+1) level, a quarter below or above the candidate's weight
(in brackets), for game turns 5 to 15 only; the other turns keep `WEIGHTS`, and the
`voronoi` and `flank` terms, whose own constants are 0, keep 100:

| Factor | Term | Low | High |
|---|---|---|---|
| `w0` | gold (82) | 62 | 103 |
| `w1` | income (110) | 83 | 138 |
| `w2` | active cells (124) | 93 | 155 |
| `w3` | units (86) | 65 | 108 |
| `w4` | active towers (81) | 61 | 101 |
| `w5` | pressure (97) | 73 | 121 |
| `w6` | standing threat (123) | 92 | 154 |
| `w7` | debt (92) | 69 | 115 |
| `w8` | shape (96) | 72 | 120 |
| `w9` | strong units (107) | 80 | 134 |
| `w10` | idle units (126) | 95 | 158 |
| `w11` | threatened cells (121) | 91 | 151 |
| `w12` | mines (109) | 82 | 136 |
| `w13` | wall (88) | 66 | 110 |
| `w14` | goal (100) | 75 | 125 |

A first screening against `ice-and-fire-v044` (runs 50503651868, 50504588826 and 50504672777)
was cancelled when the owner stopped the screenings to submit `loi` as `ice-and-fire-v045`;
each run was then screened against `ice-and-fire-v045`, which is `loi`, 400 pairs on the
run's own maps, with two controls of the candidate itself.

## Results

Runs 50506610386 (controls), 50507749870, 50508687049, 50508993109 and 50509693416, 400 pairs
each against `ice-and-fire-v045`, no faults. The controls scored +3.5 [−5.5, +12.5] and
−0.0 [−7.2, +7.2], as they should against themselves. The 32 runs:

| | | | |
|---|---|---|---|
| p01 +17.4 [−3.0, +37.9] | p02 −29.6 [−51.0, −8.5] | p03 −42.8 [−63.8, −22.1] | p04 −90.6 [−112.4, −69.5] |
| p05 −51.6 [−72.4, −31.2] | p06 −107.5 [−133.1, −83.1] | p07 −63.2 [−86.1, −40.9] | p08 −46.3 [−67.9, −25.1] |
| p09 −32.2 [−53.7, −11.0] | p10 −85.0 [−107.0, −63.7] | p11 −65.9 [−87.3, −45.0] | p12 −113.3 [−137.0, −90.6] |
| p13 −51.6 [−75.3, −28.5] | p14 −114.3 [−138.8, −90.7] | p15 −110.4 [−134.8, −87.0] | p16 −58.7 [−80.7, −37.2] |
| p17 −2.6 [−22.7, +17.5] | p18 +0.9 [−19.2, +21.0] | p19 −24.4 [−46.1, −2.8] | p20 −129.9 [−156.0, −105.3] |
| p21 −100.9 [−123.9, −78.7] | p22 −67.7 [−91.0, −45.1] | p23 −41.9 [−64.6, −19.5] | p24 −14.8 [−35.9, +6.2] |
| p25 −49.8 [−71.7, −28.4] | p26 −49.0 [−71.3, −27.0] | p27 −78.6 [−101.6, −56.3] | p28 −78.6 [−101.0, −56.9] |
| p29 −98.1 [−121.5, −75.5] | p30 −64.1 [−87.7, −41.2] | p31 −68.6 [−90.5, −47.3] | p32 −42.8 [−66.1, −19.8] |

Run p01 sets every weight a quarter higher and p17 every weight a quarter lower: both keep the
weights' balance and only scale the score of turns 5 to 15, and both land near the controls
(+17.4 and −2.6, within the noise). The other 30 runs move some weights up and others down;
they average −66 (from −130 to +1). The design's main-effects model does not fit: the runs'
spread around it is 44.6 Elo against 11.3 for the binomial error of one run, so most of the
spread comes from how the weights combine, not from any weight alone. The largest main
effects (active cells +19.7, gold +16.5, high minus low) have a standard error of about 16
once that spread is counted, so none is measured.

What this says: around `loi`, the balance between these weights matters much more than their
level, and a quarter is a large step for it: in these 30 runs, a change of balance by a quarter
lost tens of Elo almost every time. A finer design
(steps of 5 to 10%) could still find a gradient, but a gain, if any, would probably be small. Dropped;
the design's runs stay on this branch, reachable on `claude/archive` once it is archived
(ADR 0065).
