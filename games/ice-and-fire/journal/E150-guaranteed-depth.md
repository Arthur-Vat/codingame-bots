---
id: E150
date: 2026-12-13
pull_request: "#484"
parent: ice-and-fire-v041
hypothesis: Giving E120's deep step a guaranteed part of the turn at game turns 7 to 20, where today's search often uses the whole turn and the deep step rarely runs, makes the bot expose less in the early and middle game and beats `ice-and-fire-v041`.
short: "A guaranteed part of the turn for E120's deep step at game turns 7 to 20 makes the bot expose less and beats `ice-and-fire-v041`"
change: A switch `GUARANTEED` (`bots/plan/src/search.rs`, `lean_for`): within its game turns, `LEAN_DEPTH`'s deep step (2 candidates, their 2 worst replies, a whole turn search of ours after each) runs in every turn, today's search being cut to a share of the turn; elsewhere `LEAN_DEPTH` as in v041 (in free time only).
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "below v041 in screening (g75 −11.5, g60 −17.6, control −2.4)"
decision: dropped
cg_rank: not reported
---

## Why

The owner asked (2026-12-13) whether the bot would expose less by looking more turns ahead
in the early and middle game, game turns 7 to 20, and whether that direction is worth
pursuing, before any release. The study
[2026-12-13-dynamic-depth.md](../research/codingame/2026-12-13-dynamic-depth.md) found:
- v041's deep step (E120) runs only when the climbs end before the time: in 92% of the turns
  at game turns 7 to 9, but in about 40% at 13 to 20 (its section 4);
- the climbs' last quarter changes the plan played by 20 or more in only 4 to 6% of the
  turns (its section 10);
- the costly misses in win chances are most frequent at game turns 7 to 9 (its section 11);
- offline, whether depth picks the better of two close plans could not be settled (its
  sections 13 and 14).

E119 gave the deep step half of every turn at every game turn, which lost 13 Elo (`l2t`).
Since then the search got faster (E124, E126) and the free-time version gained (E120).
This experiment asks only whether guaranteed depth in game turns 7 to 20 is a direction
worth tuning.

## The change

`GUARANTEED: Option<(u32, u32, u32)>`: the first and last game turns, and today's search's
share of the turn there. `None` is v041.

## Variants and decision rules

Set before the screening, against `ice-and-fire-v041`, 1,600 pairs each over 4 shards:

| Variant | `GUARANTEED` |
| --- | --- |
| `control` | `None` (v041) |
| `g75` | `Some((7, 20, 75))`: the climbs' last quarter goes to the deep step |
| `g60` | `Some((7, 20, 60))` |

- Worth pursuing: a variant at least 8 Elo above the control, its interval above 0. Then a
  confirmation on a fresh seed, and the tuning as a later experiment.
- Inconclusive: a variant above the control but not clearly. Then one confirmation of the
  best variant, 3,200 pairs on a fresh seed.
- Not worth pursuing: both variants at or below the control. The evaluation becomes the
  next target.
- More timeouts than the control count against a variant.

## Results

Screened on GitHub (run 49144865810), 1,600 pairs each against `ice-and-fire-v041`, the
run's own maps, 4 shards, at CodinGame's speed and real limit. The commits are
`d1c1dd3a5` (control), `9ac0e81a1` (`g75`) and `07e215d7f` (`g60`), on the branch
`claude/ice-and-fire-e150-guaranteed-depth`.

| Experiment | Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|---|
| E150 | control | -2.4 [-9.7, +4.9] |
| E150 | g75 | -11.5 [-21.9, -1.1] |
| E150 | g60 | -17.6 [-28.2, -7.0] |

One timeout in the control's 3,200 games, none in the others; no crash or invalid move.

- Both variants are below the control, by about 9 and 15 Elo. The larger the share taken
  from today's search, the larger the loss.
- At game turns 7 to 9 the deep step already runs in 92% of the turns (the study's
  section 4), so the cut binds mostly where today's search uses the whole turn, at game
  turns 10 to 20. There, the time the climbs lose is worth more than what the deep step
  does with it.
- It does not say whether the deep step adds anything with that time: a cut with nothing
  after it would. E151 measures it, and tries the deep step only on close calls.

Decision: dropped. The owner chose (2026-12-13) to try another form of depth (E151).
