---
id: E193
date: 2026-12-19
pull_request: "#498"
parent: ice-and-fire-v045
hypothesis: E188's opening factors, whose low corner E189's candidate `loi` takes, gain more one step further the same way, and its one factor that gained upward (`L1_FREE`) gains around `loi` too.
short: "E188's opening factors, whose low corner E189's candidate `loi` takes, gain more one step further the same way, and its one factor that gained upward (`L1_FREE`) gains around `loi` too"
change: None in the bot by itself; six variants of E189's candidate `loi` (`ice-and-fire-v045`), each a commit of the branch.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "`s2` −37.1 over `ice-and-fire-v045`; `f5` +11.3 in 800 pairs, then +1.5 [−7.8, +10.9] in 1,600"
decision: dropped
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

A first screening against `ice-and-fire-v044` (run 50502974206) was cancelled when the owner
stopped the screenings to submit `loi` as `ice-and-fire-v045`; the variants were then screened
against `ice-and-fire-v045`, which is `loi`, 800 pairs on the run's own maps.

## Results

Run 50506445560, against `ice-and-fire-v045`, 800 pairs each, no faults:

| Variant | Elo over ice-and-fire-v045 [95%] |
|---|---|
| `f6` | −5.2 [−20.2, +9.7] |
| `f5` | +11.3 [−1.7, +24.3] |
| `h5` | −13.9 [−28.7, +0.8] |
| `s2` | −37.1 [−52.4, −21.9] |
| `h5s2` | −32.7 [−48.2, −17.3] |
| `f6h5s2` | −40.6 [−56.2, −25.1] |

One more step of E188's directions (`s2`) loses clearly, alone or combined: `loi`'s corner
is as far as those factors go. Handing over at turn 5 (`h5`) does not help, nor does `L1_FREE`
6. `f5` alone hinted at a gain, not significant.

## Confirmation

On the owner's choice, `f5`, E192's lead `mine4` (`EARLY_MINE_PER_CELLS` 4, commit db41c968e)
and both (`f5m4`, 2d8c70473) were screened again against `ice-and-fire-v045`, 1,600 pairs each
on the run's own fresh maps (run 50512495353, no faults):

| Variant | Elo over ice-and-fire-v045 [95%] |
|---|---|
| `f5` | +1.5 [−7.8, +10.9] |
| `mine4` | −3.3 [−12.7, +6.1] |
| `f5m4` | −4.6 [−14.2, +5.1] |

`f5`'s first +11.3 does not repeat: over both runs it is about +5, and nothing here clears the
noise. Dropped; the variants stay on this branch, reachable on `claude/archive` once it is
archived (ADR 0065).
