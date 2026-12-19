---
id: E193
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v044
hypothesis: E188's opening factors, whose low corner E189's candidate `loi` takes, gain more one step further the same way, and its one factor that gained upward (`L1_FREE`) gains around `loi` too.
change: None in the bot by itself; six variants of E189's candidate `loi` (`ice-and-fire-v045`), each a commit of the branch.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---

## Why

E189's candidate takes E188's fifteen factors at their low corner and E190's step. A further
step of E190's factors lost (E189, run 50498138322), but E188's directions were never tried
beyond its corner, and E188's design found `L1_FREE` better high (+8.7, standard error 4.2)
while the corner sets it low. Around `loi`:

- `f6` and `f5`: `L1_FREE` 6 or 5 (4 in `loi`);
- `h5`: the search takes over at game turn 5 (`HANDOVER_TURN`, 6 in `loi`);
- `s2`: one more step of E188's next clearest factors: `OPENING_HORIZON` 14 (16),
  `L1_OVER` 2 (4), `EARLY_MINE_BONUS` 2 (4) and `OPENING_CROWD` 0 (1);
- `h5s2`: `h5` and `s2`; `f6h5s2`: all three.

Each is screened against `ice-and-fire-v044`, 800 pairs on the run's own maps; `loi` itself
scored +37.9 and +58.1 there (E189).
