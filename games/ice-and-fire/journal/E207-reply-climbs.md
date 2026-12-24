---
id: E207
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: The opponent's model gave the clearest leads around `ice-and-fire-v046` (E202: a larger memory of its replies, longer reply climbs); a second climb of the opponent's in each reply search, barred from the first one's first action, finds replies of another kind for the memory and beats `ice-and-fire-v046`, at the same tries or more.
short: "A second climb of the opponent's in each reply search, from another first action, finds replies of another kind and beats `ice-and-fire-v046`"
change: "`REPLY_CLIMBS` (1 before E207, 2 in v046): 2 climbs of 300 tries, 2 of 200, or 3 of 200."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "rc2 +19.7 and +21.3 against v046; v046 with it accepted against v045 at +15.0 [+4.2, +25.8] (1,440 pairs, #499 at `46f65e5`)"
decision: promoted (#499)
cg_rank: none
---
## Why

Each reply search adds to the memory the opponent's lethal chain, its best
cuts, a greedy turn and one climb of its own (E019). In E202, a memory of
10 replies beat one of 6 by +15.2 Elo and reply climbs of 400 tries beat
200 by +7.6: what the search knows of the opponent's answers weighs more
than more climbs of ours (64 against 48 climbs: −2.7). A second climb,
barred from the first one's first action as our own climbs are (E014),
finds the opponent's next-best plan, a reply of another shape than the
best one.

## Change

`search.rs`: after the opponent's climb, `replies` runs `REPLY_CLIMBS − 1`
more, each with its own `REPLY_EVALS` tries and barred from the first
actions of the climbs before. At 1 (as before E207) the answers on the 40
positions of the time bank are those of v046. At 2, 27 of the 40 answers
change and the search takes 13.0% more instructions (2,717.3 M against
2,404.8 M).

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v046` (the
candidate's file on the experiment's branch) at CodinGame's speed and time,
on the run's own maps.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50558128045 | rc2 | `REPLY_CLIMBS` 2 | 1,200 | +19.7 [+8.0, +31.5] |
| | rc2e200 | `REPLY_CLIMBS` 2, `REPLY_EVALS` 200 | 1,200 | +9.6 [−2.2, +21.3] |
| | rc3e200 | `REPLY_CLIMBS` 3, `REPLY_EVALS` 200 | 1,200 | −2.3 [−14.0, +9.3] |

No faults. Two climbs of 300 tries lead clearly; at 200 tries each less,
and three climbs of 200 not at all, which costs the most. A confirmation on
other maps follows, alone and with E205's and E206's changes.

Confirmation on other maps (seed 210), alone and with E205's and E206's
changes:

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50560065435 | rc2b | `REPLY_CLIMBS` 2 | 1,600 | +21.3 [+11.4, +31.3] |
| | rc2relm12 | rc2, `RELATIVE_DAMAGE`, `MEMORY_CAP` 12 | 1,600 | +17.6 [+7.4, +27.8] |
| | rc2s4 | rc2, `MEMORY_CAP` 12, `REPLY_EVALS` 400, `KILLABLE_MOVER_PCT` 50, `REPLY_CUT_EXTRA` 2 | 1,600 | +15.0 [+4.9, +25.1] |
| | rc2relm12k | rc2relm12, `KILLABLE_MOVER_PCT` 50, `REPLY_CUT_EXTRA` 2 | 1,600 | +15.6 [+5.6, +25.7] |

No faults. Two climbs hold on other maps, +21.3 after +19.7; E205's and
E206's changes add nothing on top of them, and a little less. The second
climb and the larger memory may both buy the same thing, replies of other
kinds. Two climbs alone go into the candidate `ice-and-fire-v046`, whose
answers on the 40 positions of the time bank are those of rc2.
