---
id: E197
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v045
hypothesis: Speed-ups that change some answers (fewer macro cuts inside a climb), or more climbs at the same time, let v045's search try more plans in CodinGame's time than the little they change costs, and beat `ice-and-fire-v045`.
short: "Speed-ups that change some answers, or more climbs at the same time, let v045's search try more plans in CodinGame's time than the little they change costs, and beat `ice-and-fire-v045`"
change: `CUT_STEPS`, the steps of a climb whose actions include the macro cuts (every step in v045), and `MAX_CLIMBS` raised alone, at the same time.
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "judged in E199's candidate"
decision: promoted (#499)
cg_rank: none
---
## Why

The owner (2026-12-19) asked for speed-ups that need not be exact if they
change the search's predictions little. E156 values twice the time and caps
at about +38 Elo over v042.

## Profile

A callgrind profile of v045 on 12 positions of the speed bank at 600 tries:
our climbs about 55% of the work, the opponent's reply climbs 32%; the
evaluation 48% (its cost floods, `margin_and_reach`, 16%; the shape term's
weakness 8%); the engine's `apply` 25%; the generation of actions 18%, of
which the cut finder's macro cuts 12%. The plans scored against the memory's
replies (`rate`) take 65%.

Instructions on 40 positions of the bank at 600 tries (callgrind, which
does not depend on the machine), and the answers that differ from v045's:

| Change | Instructions | Answers that differ |
|---|---:|---:|
| v045 | 2,283 M | |
| macro cuts at a climb's first step only (`CUT_STEPS` 1) | −6.9% | 26 of 40 |
| macro cuts at its first two steps (`CUT_STEPS` 2) | −4.7% | 16 of 40 |
| opponent's climb at 150 tries (`REPLY_EVALS`) | 0.0% | 0 of 40 |
| opponent's climb at 60 tries | −9.7% | 16 of 40 |
| memory of 6 replies (`MEMORY_CAP`) | −6.1% | 21 of 40 |
| 1 reply cut (`REPLY_CUTS`) | −3.7% | 18 of 40 |

No knob gives a large speed-up: the work is spread, and every change of the
search's inputs changes many answers (E196's evaluation term changes 26 of
40 too), so the agreement says little of the strength. On 2 local pairs of
v045 against itself at CodinGame's time scale, 22% of the turns after the
first stopped at the cap of 32 climbs, the others out of first actions or at
the time; the median turn took 15 ms. The opponent's climb rarely reaches
its 300 tries.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v045` at
CodinGame's speed and time, on the run's own maps; no faults on either side.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50528772012 | control | none | 800 | −1.3 [−7.1, +4.5] |
| | cl48 | `MAX_CLIMBS` 48 | 800 | +14.8 [+3.5, +26.1] |
| | cl64 | 64 | 800 | +4.3 [−7.1, +15.8] |
| | cs2 | `CUT_STEPS` 2 | 800 | −12.2 [−23.5, −0.8] |
| | cs2c40 | `CUT_STEPS` 2, `MAX_CLIMBS` 40 | 800 | −1.7 [−12.8, +9.4] |
| 50530564995 | control | none | 1,200 | +0.9 [−4.4, +6.1] |
| | cl40 | `MAX_CLIMBS` 40 | 1,200 | −0.0 [−9.3, +9.3] |
| | cl48 | 48 | 1,200 | +3.5 [−5.9, +12.8] |
| | cl56 | 56 | 1,200 | +13.9 [+4.8, +23.0] |

Fewer macro cuts inside a climb lose: what they save does not pay for the
cuts missed. More climbs gain a little; 48 led then was level, 56 led.
