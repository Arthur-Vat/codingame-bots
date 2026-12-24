---
id: E206
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: The memory keeps the opponent's replies whose evaluation after them is lowest, so the replies to weak plans fill it by their plan's weakness rather than by the harm they do; measuring each reply's damage from the opponent's pass after the same plan keeps the replies that hurt most, which E202 found to matter (a larger memory +15 Elo), and beats `ice-and-fire-v046`.
short: "Keeping in the memory the replies that lower their plan's evaluation most, rather than those after which it is lowest, beats `ice-and-fire-v046`"
change: "`RELATIVE_DAMAGE` (false before E206, true in v046 with E211): a reply's damage is the evaluation after it less the evaluation after the opponent passes; alone, with `MEMORY_CAP` 12, and with `MEMORY_CAP` 12 and `REPLY_EVALS` 400 (E205)."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "relm12k +14.6 against v046 (2,400 pairs), +27.6 against v045 (E209)"
decision: promoted (#499)
cg_rank: none
---
## Why

After each climb, the opponent's replies to the plan found (its lethal
chain, its best cuts, a greedy turn, a climb of its own) join the memory,
which keeps the `MEMORY_CAP` replies with the lowest evaluation after them
for the plan they were found for, and scores every later plan against them,
the lowest first. A reply found against a weak plan scores low because the
plan was weak: it may push out a reply that hurts good plans more. In E202,
a memory of 10 replies beat one of 6 by +15.2 Elo (z 4.2), so which replies
the memory keeps matters.

## Change

`search.rs`: with `RELATIVE_DAMAGE`, `answers` also evaluates the position
after the opponent passes and takes each reply's damage as the evaluation
after it less that one. Off by default: the answers on the 40 positions of
the time bank are those of v046. On, 17 of the 40 answers change and the
search takes 2.5% more instructions (2,466.0 M against 2,404.7 M).

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v046` (the
candidate's file on the experiment's branch) at CodinGame's speed and time,
on the run's own maps.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50556588892 | rel | `RELATIVE_DAMAGE` | 1,200 | −1.2 [−12.3, +10.0] |
| | relm12 | rel, `MEMORY_CAP` 12 | 1,200 | +14.2 [+3.5, +24.9] |
| | relm12r4 | relm12, `REPLY_EVALS` 400 | 1,200 | +8.1 [−2.3, +18.6] |

No faults. The relative damage with a memory of 12 is the first variant
since v046 whose interval clears zero; a memory of 12 alone scored +2.9 in
E205, the relative damage alone −1.2. A confirmation on other maps follows.

Confirmation on other maps (seed 209):

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50559444386 | relm12 | as above | 2,400 | +3.6 [−3.9, +11.2] |
| | relm14 | rel, `MEMORY_CAP` 14 | 2,400 | +8.1 [+0.5, +15.8] |
| | relm12k | relm12, `KILLABLE_MOVER_PCT` 50, `REPLY_CUT_EXTRA` 2 | 2,400 | +14.6 [+7.0, +22.2] |
| | relm16 | rel, `MEMORY_CAP` 16 | 2,400 | −4.1 [−11.7, +3.6] |

No faults. relm12 falls back to +3.6 on these maps; the relative damage
with a memory of 12, E204's half count of killable movers and the replies'
longer cuts together hold at +14.6. A memory of 16 is too many.

With E207's two reply climbs (run 50560065435, 1,600 pairs each, against
`ice-and-fire-v046`), this experiment's changes add nothing: two climbs
alone +21.3 [+11.4, +31.3], with them +15.0 to +17.6. Set aside then.

Against `ice-and-fire-v045`, the SPRT's baseline, relm12k led v046a by
+6.5 (E209), and its settings go into `ice-and-fire-v046` with E211's rko2.
