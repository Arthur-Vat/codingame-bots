---
id: E157
date: 2026-12-15
pull_request: "#490"
parent: ice-and-fire-v042
hypothesis: Exact speed-ups that make v042's search about 30% faster without changing any of its answers let it try more plans in CodinGame's time and beat `ice-and-fire-v042` (about +19 Elo expected from E156's +38 for twice the time).
short: "Exact speed-ups of v042's search (early exit, evaluation and cut caches, engine shortcuts, faster weakness floods), about 30% faster with the same answers, let it try more plans and beat `ice-and-fire-v042`"
change: (1) `tactics/src/eval.rs`, `may_threaten`: an early exit from the HQ threat check when the opponent cannot afford any chain to our HQ. (2) `bots/plan/src/eval.rs`, `eval`: a 4,096-slot cache of the evaluation by an exact key. (3) `bots/plan/src/cuts.rs`: a cache of the cut finder keyed by what it reads. (4) Engine: per-cell entry checks (`can_enter`), no refill of the opponent's land after a capture that cannot split it, a one-cell grow of our land; the Fx hasher in the cut index and the planner's gains. (5) `policy/src/plan.rs`: the planner's lethal search skipped out of the gold's reach. (6) `weakness_near`: floods started from the cells nearer the HQ than the joint.
release: ice-and-fire-v043
sprt: accepted
elo: +8.4 [+1.8, +15.0]
pairs: 2400
full_time: +8.4 [+1.8, +15.0]
screening: "SPRT on #490 at `8cf8a26`"
decision: promoted, merged below +15 on the owner's choice
cg_rank: Legend, 2nd of 104 (2nd of 954 overall), score 33.59 (leader 37.09), ranking ended 2026-12-16: submitted through the API on the owner's approval before the SPRT ended, without test games (the test-game limit was used up) (submission 42017420); 3 of its 160 ranking games lost to a timeout of ours
---

## Why

The owner asked (2026-12-15) for a faster core, then for exact speed-ups first. A
measure of where the search's time goes (100 positions of the speed bank, 600 tries)
found the evaluation at 51.6% of it, and its check of a threat to our HQ at 7.5%,
although the check finds no threat 99% of the time. The same positions also come
back: 37% of the evaluations in one search are of a position already evaluated.

## The changes

1. **Early exit.** The evaluation of a position where we are to act asks whether the
   opponent, at its next start of turn, can pay a chain of trainings to our HQ. At
   that start of turn its gold is at most its gold now, plus one a cell it owns and four
   a mine on them (no upkeep counted, never below 0). A training costs at least 10 and
   takes one cell next to its land, and a unit may first step one cell. So if no cell
   it owns lies within gold / 10 steps of our HQ (side to side), and no unit within one
   more, no chain is affordable and the search is skipped. Over the speed bank at 600
   and 2,000 tries, every skipped check was asserted to find no threat when searched:
   it never did. It skips 79% of the checks at 600 tries, 73% at 2,000.
2. **Evaluation cache.** 4,096 slots, one entry a slot, keyed by everything the
   evaluation reads: both sides' cells, active cells, units and their levels, mines,
   towers, the units that may move, the map's cells and mine spots, gold, income, the
   seat, the side to act, the league, the game turn and the outcome. About 1.5 MB.

All 200 answers of the speed bank are unchanged at 600 and 2,000 tries (`speed
--expect`), with the caches emptied before each position.

| Build | CPU time, speed bank at 600 tries (median of 15) |
| --- | ---: |
| v042 | 2.065 s |
| (1) | 1.932 s (−6%) |
| (1) and (2) | 1.690 s (−18%) |

Instructions (valgrind): v042 22.995 billion, (1) 21.924 billion (−4.7%).
A local match of (1) and (2) against v042 at CodinGame's limit, 200 pairs:
−1.7 [−28.4, +24.9], 5 timeouts against v042's 12.

## Tried and left out

- Bigger caches (the whole evaluation in 2^17 slots, the action lists, the opponent's
  replies): no faster once measured fairly, and more timeouts at 45 MB. An earlier
  reading of 2.5× was an artifact of the speed tool keeping the fastest of three runs
  while the caches carried over between them.
- Patching the states after a reply rather than replaying it: exact (checked equal on
  every patched state), but only 5.6% to 15% of the states qualify.

## Screening

Run 49516267744 on GitHub, 1,600 pairs a variant (4 shards) against
`ice-and-fire-v042` at CodinGame's speed and limit, the run's own maps:

| Variant | Commit | Elo over ice-and-fire-v042 [95%] | Timeouts (variant / v042) |
|---|---|---|---|
| control | b1b61fd71 (v042's code) | +1.7 [-5.6, +9.1] | 1 / 1 |
| exit | 1d33a36b0 | +2.0 [-6.5, +10.4] | 2 / 0 |
| exitcache | 226922b69 | +8.9 [-0.3, +18.1] | 0 / 0 |

The early exit alone is level with the control, as its 6% of time would
predict (about +3 Elo by E156). Early exit and cache score 7 above the
control, near the +9 that 18% less time predicts, but within a
screening's noise (controls have read from -8 to +11).

The owner chose to carry exitcache forward and to add more exact
speed-ups on top (branches `claude/ice-and-fire-cut-cache`, then
`claude/ice-and-fire-speed-pack`): a cache of the cut finder, per-cell
entry checks, no refill of the opponent's land when a capture cannot
split it, the Fx hasher, a bound on the replies' lethal search, a
one-cell grow of our land, and weakness floods started nearer the joint.
Debug builds check the per-cell entry checks, the planner's lethal bound
and the new weakness floods against the old code on every call, and the
opponent's and our land after a capture against a fresh flood at the start
of each turn; the cut cache's hits and the early exit were checked against
a fresh search while they were written, not in the code. The answers on the
speed bank are identical at 600 and 2,000 tries. CPU time against v042,
paired runs with one-crate LTO: -29.8% ± 1.0%.

Run 49593163909, 1,600 pairs a variant (4 shards) against
`ice-and-fire-v042`, the run's own maps:

| Variant | Commit | Elo over ice-and-fire-v042 [95%] | Timeouts (variant / v042) |
|---|---|---|---|
| control | b1b61fd71 (v042's code) | +1.3 [-7.0, +9.6] | 1 / 1 |
| stack | 8dfdeeeed | +30.0 [+20.3, +39.8] | 1 / 1 |

The whole stack scores 29 above the control, more than the +19 that
30% less time would predict from E156 (2x time, +38), but within a
screening's noise of it.

## SPRT

On #490 at head `3ee82f9c0`, at CodinGame's speed and real limit, in blocks
of 10 pairs over 8 runners, on the candidate's own seed 174919125396175192
(ADR 0066) ([run 49888162334](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49888162334)):
the smoke test against `random` won its 100 pairs; against
`ice-and-fire-v042`, after 1,040 pairs (2,080 games), +20.1 [+6.6, +33.5],
LLR 3.22 (bounds ±2.94), but rejected for faults: 48 timeouts of v043 in
2,080 games, over the 20 allowed. v042 timed out 50 times in the same games
(8 in 1,920 in its own SPRT), on every runner: the runners were slow, not
the candidate, whose CodinGame ranking lost 3 of 160 games to a timeout, as
v042's did. The owner asked to run the SPRT again with the review's fixes.

At head `7662bbf57`, with the review's fixes
([run 49921083423](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49921083423)):
after 1,440 pairs, +15.9 [+4.6, +27.3], LLR 3.27, again rejected for faults:
35 timeouts of v043 and 40 of v042 in 2,880 games.

The runners were not slow. The calibration bundled its workload from the
branch's sources, and E157 made that workload about 3.5 times faster, so
both runs gave each bot about a tenth of CodinGame's time
([ADR 0070](../../../docs/adr/0070-ice-and-fire-frozen-calibration-workload.md)).
The two estimates above were measured at that fraction.

After ADR 0070 (#492, a frozen workload measured on CodinGame), at head
`8cf8a2617`
([run 50004755744](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50004755744)):
the smoke test won its 100 pairs; against `ice-and-fire-v042`, after 2,400
pairs (4,800 games), +8.4 [+1.8, +15.0], LLR 2.99 (bounds ±2.94),
**accepted**, with no timeout on either side. The runners' time scales went
from 0.684 to 1.463.

The gain at CodinGame's time is about half the +16 to +20 measured at a
tenth of it, and below the +19 that E156 predicted from 30% less time. Below
+15, it would have waited for the next experiment (ADR 0062); the owner
chose to merge it at once (2026-12-17, "Merge it now"), since v043 was
already the bot submitted on CodinGame.
