---
id: E101
date: 2026-11-27
pull_request: "#400"
parent: ice-and-fire-v034
hypothesis: v034 ends a third of its turns with time left, and spends tries and replies on actions and answers that rarely matter; using the time left (a higher cap on climbs, a second look at the best plans' replies, climbs restarted from the best plan) or pruning (no far trainings, fewer replies) gives the search more of what decides games, and beats ice-and-fire-v034.
short: "Using the time v034 leaves (a higher cap on climbs, a second look at the best plans' replies, climbs restarted from the best plan) or pruning (no far trainings, fewer replies) beats `ice-and-fire-v034` (candidate `ice-and-fire-v035`: no trainings more than 3 steps from the enemy)"
change: Switches in `search.rs` and `actions.rs` that leave v034 as it plays, one variant commit for each, screened against ice-and-fire-v034; the candidate ice-and-fire-v035 offered trainings only on cells at most 3 steps from the enemy's land (`FAR_TRAININGS` 3), the only variant above the control, and was rejected by the SPRT.
release: none
sprt: rejected
elo: −0.6 [−8.5, +7.2]
pairs: 2240
full_time: −0.6 [−8.5, +7.2]
screening: none
decision: dropped
cg_rank: none
---

## Why

The owner asked to prune the search toward the plans and replies that
matter and to use the whole time again (2026-11-27), after E100 made the
same search about 45% cheaper. In 8 local self-play pairs of each release
at CodinGame's speed, from game turn 7, v034 makes 43% more tries a turn
than v033 (602 against 421), not the 80% the instructions allow: 26% of
its turns reach the cap of 32 climbs (`MAX_CLIMBS`; v033 5%), 75% try
every first action (57%), and 31% end before 30 ms (8%).

E099's counts in v033's games: level-1 trainings more than 3 steps from
the enemy's land were 13.6% of the tries and 0.8% of the actions chosen;
bronze's greedy turn decided 2 to 4% of the scores for about 6% of the
turn; one cut in the replies played as well as three (+7.0, level); the
opponent's own climb decided 82% of the scores. E098 found that more
climbs of the opponent for the plan chosen were level (+4.8) when they
took time from the search.

## Change

Switches, each leaving v034 as it plays (the same answers and scores on
the 2,031 positions of v033's CodinGame games at 600 tries):

- `MAX_CLIMBS` (32): the most climbs in a turn.
- `SPARE_CHECK`, `SPARE_PLANS` (none, 3): when the climbs end before
  their deadline, the best plans have their replies searched again with
  that many climbs of the opponent (each barred from the first actions of
  the earlier ones), while the longest reply search of the turn times
  that many still fits before the deadline.
- `RESTART` (off): once every first action has started a climb, the
  climbs start again from the best plan less one of its commands, each in
  turn.
- `FAR_TRAININGS` (none): trainings are offered only on cells at most
  that many steps from the enemy's land (for the opponent's climb too).
- `REPLY_GREEDY` (on) and `REPLY_CUTS` (3): the replies' greedy turn and
  number of cuts.

## Screening

Variants against `ice-and-fire-v034`, 800 seat-swapped pairs each, whole
games at CodinGame's limits, 2 shards
([run 46054521377](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46054521377)):

| Variant | Change | Elo over v034 [95%] |
| --- | --- | ---: |
| `off` | none (control) | +11.3 [+2.7, +19.9] |
| `cap64` | `MAX_CLIMBS` 64 | +3.9 [−7.1, +14.9] |
| `capinf` | no cap on climbs | +1.7 [−8.8, +12.3] |
| `spare` | `SPARE_CHECK` 4 climbs, 3 plans | −6.9 [−19.4, +5.5] |
| `restart` | `RESTART` | +0.4 [−8.9, +9.7] |
| `nofar` | `FAR_TRAININGS` 3 | +16.1 [+3.6, +28.6] |
| `lean` | `REPLY_GREEDY` off, `REPLY_CUTS` 1 | −5.6 [−18.9, +7.6] |

Commits: `off` `b04ff1b`, `cap64` `e510898`, `capinf` `2e6bd62`, `spare`
`f6786e6`, `restart` `8179a66`, `nofar` `9a90cbf`, `lean` `98f2115`. One
timeout of v034 against `lean`; no other fault.

The control, which plays as v034, scored +11.3 with an interval that
leaves out 0: the run-to-run noise of a screening of 800 pairs is about
that large, so every variant is read against the control rather than 0.
None stands clearly above it. `nofar` is the highest (+16.1, +4.8 over
the control); the higher caps use the time (median answer 34 ms against
27 for v034 on the same runner) for nothing measurable (+3.9, +1.7); the
spare check and the lighter replies are a little below (−6.9, −5.6), the
restarts level (+0.4).

## The candidate

E102's screening (1,600 pairs against v034,
[run 46056838757](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46056838757)) played `nofar`
again: +13.3 [+4.2, +22.3], its control −7.8 [−13.6, −2.0]. Positive in
both screenings and above the control in each (by 4.8 and 21.1), it is
the candidate: `ice-and-fire-v035` is v034 with `FAR_TRAININGS` 3 (the
other switches as in v034). The owner asked for its SPRT, and for a larger
screening of E102's other variants meanwhile (2026-11-27).

## SPRT

On #400 at `49fed59`, in blocks of 10 pairs over 8 runners calibrated to
CodinGame's speed and real limit
([run 46060784599](https://github.com/Arthur-Vat/codingame-bots/actions/runs/46060784599)):

```
ice-and-fire-v035 vs ice-and-fire-v034: 4480 games, 2240 complete pairs
  ice-and-fire-v035: 2236 wins, 0 draws, 2244 losses (score 49.9%)
  Elo of ice-and-fire-v035 over ice-and-fire-v034: -0.6 [-8.5, +7.2] (95%, from pairs)
  pairs by ice-and-fire-v035's points (0, 1/2, 1, 3/2, 2): [334, 0, 1576, 0, 330]
  ice-and-fire-v035 faults: 3 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v034 faults: 0 timeouts, 0 crashes, 0 invalid answers
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR -3.52 (bounds -2.94, 2.94) after 2240 pairs
Verdict: REJECTED: ice-and-fire-v035 is not stronger than ice-and-fire-v034
```

(The first SPRT run, on `bc7506e`, was cancelled after three minutes by a
Markdown commit.) The smoke test against `random`: 200 wins in 200 games.

## What was learned

Dropped. Leaving out the trainings far from the enemy plays as v034
(−0.6 over 2,240 pairs); its two screenings (+16.1 on 800 pairs, +13.3 on
1,600) were noise. So were the controls, which play as v034 and scored
+11.3 and −7.8 with intervals that left out 0: a screening's error is
larger than its interval says, about ±15 Elo whatever the number of pairs,
so an effect of 10 to 15 Elo cannot be told from noise by a screening and
needs an SPRT (or several screenings on other seeds). Using the time v034
leaves (more climbs, a second look at the best plans' replies, restarts)
did nothing measurable either: at v034's speed, the search's own model,
not its time, limits it.

The code stays reachable on the branch `claude/ice-and-fire-e101-full-turn`
(commits up to `49fed59c`: the switches `MAX_CLIMBS`, `SPARE_CHECK`,
`SPARE_PLANS`, `RESTART`, `FAR_TRAININGS`, `REPLY_GREEDY` and the variants;
the release `ice-and-fire-v035` was removed from this pull request).
