---
id: E201
date: 2026-12-19
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: Some of the switches E199 left at one value, or did not stack, have better values around `ice-and-fire-v046`: the root's cuts longer still and more of them, the opponent's cuts 2 cells longer in its replies (each led over v045 in E198), the kill threat at another share, and a memory of the opponent's replies smaller (cheaper, for more climbs) or larger.
short: "Some switches E199 left at one value have better values around `ice-and-fire-v046`: longer root and reply cuts, another kill share, a smaller or larger memory of replies"
change: One switch a variant: `ROOT_CUTS` (8, 12), `REPLY_CUT_EXTRA` 2, both, `KILL_THREAT_PCT` 35, `MEMORY_CAP` 6 or 10 (8 in v046).
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "rx2 +6.9, mem10 +9.8, others −4.9 to +5.2 (screening, 1,200 pairs)"
decision: dropped (leads to E202, E205)
cg_rank: none
---
## Why

Within the campaign that stacks gains until an SPRT shows +40 Elo, E199
froze `ice-and-fire-v046` from the screenings against v045. In E198, the
root's cuts (8, 12) and the replies' cuts 2 cells longer led by +20 together
with 56 climbs, against +9.6 for (7, 8) with them; v046 keeps (7, 8) and no
longer replies. The kill threat led at 25% over 10% and 50%. E197 measured a
memory of 6 replies 6% cheaper; with v046's turns bound by the time, what it
saves buys climbs. Screened against v046 directly, so that each variant's
estimate is its change on top of it.

## Screening

On GitHub (`screen.yml`), each variant against `ice-and-fire-v046` (the
candidate's file on the experiment's branch) at CodinGame's speed and time,
on the run's own maps.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50548138697 | rc8 | `ROOT_CUTS` (8, 12) | 1,200 | −4.9 [−13.0, +3.2] |
| | rx2 | `REPLY_CUT_EXTRA` 2 | 1,200 | +6.9 [−0.7, +14.6] |
| | rc8rx2 | both | 1,200 | +4.1 [−4.4, +12.5] |
| | kt35 | `KILL_THREAT_PCT` 35 | 1,200 | +5.2 [−5.6, +16.1] |
| | mem6 | `MEMORY_CAP` 6 | 1,200 | +5.2 [−5.7, +16.1] |
| | mem10 | `MEMORY_CAP` 10 | 1,200 | +9.8 [−0.4, +20.1] |

`kt35` timed out once in its 2,400 games (its side's only fault); no other
faults. No variant stands clear of v046: the replies' longer cuts and a
larger memory lead by 7 to 10, within the noise.

Dropped as it stands: its leads, a larger memory and the replies' longer
cuts, went on into E202's design and E205.
