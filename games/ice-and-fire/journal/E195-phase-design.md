---
id: E195
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v044
hypothesis: Around E189's candidate `loi`, the evaluation's weights for game turns 5 to 15 alone (E176's `PHASE_WEIGHTS`) have better values than the weights of the whole game, and a screening design over 15 of them at once finds which way each should move.
change: None in the bot by itself; 32 design runs, each a commit of the branch with 15 of the 17 `PHASE_WEIGHTS` at their low or high level, from E189's candidate `loi` (`ice-and-fire-v045`).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
decision: pending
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

Each run is screened against `ice-and-fire-v044`, 400 pairs on the run's own maps, with two
controls of the candidate itself.
