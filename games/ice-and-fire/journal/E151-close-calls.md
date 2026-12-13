---
id: E151
date: 2026-12-13
pull_request: "#NN"
parent: ice-and-fire-v041
hypothesis: Giving E120's deep step the rest of the turn at game turns 7 to 20 only when today's two best plans score close, rather than in every turn (E150), keeps the climbs' time where it matters and beats `ice-and-fire-v041`.
change: A switch `CLOSE` (`bots/plan/src/search.rs`, `close_for`): within its game turns, today's search is either cut to a share of the turn with nothing after it, or checked once at the time its climbs would stop with that share, and when its two best plans then score within a gap, the climbs stop and `LEAN_DEPTH`'s step takes the rest of the turn; elsewhere, and in turns that are not close, v041.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

E150 gave the deep step a quarter or 40% of every turn at game turns 7 to 20, and lost 9
and 15 Elo against its control. The owner chose (2026-12-13) to try another form of depth
before turning to the evaluation. Two questions are left:

- Does the deep step add anything with the time it took? E150 cannot say: a cut with
  nothing after it can.
- Does it pay where it should matter most, when today's two best plans are near ties for
  the evaluation? The study
  [2026-12-13-dynamic-depth.md](../research/codingame/2026-12-13-dynamic-depth.md)
  found them near ties in score (a median 0.03 log-odds apart, its section 12).

The goal is to know whether depth is a direction worth pursuing, not a release.

## The change

`CLOSE: Option<(u32, u32, u32, Option<i64>)>`: the first and last game turns, today's
search's share of the turn, and the gap in points.

- With no gap, a cut turn: today's search has its share, as in E150, and the deep step does
  not run, even in free time.
- With a gap, today's search keeps the whole turn. It is checked once, between two climbs,
  after the time its climbs would stop with the share (as E150's would). When its two best
  plans then score within the gap, the climbs stop and the deep step takes the rest of
  the turn. Otherwise the turn goes on as in v041, the deep step running in free time only.
- In turns where the climbs end before the check, which are most turns at game turns 7 to
  9 (the study's section 4), nothing changes: the deep step already runs there.

`None` is v041. The bot reports whether a turn was a close call in `Thought::close`.

## Variants and decision rules

Set before the screening, against `ice-and-fire-v041`, 1,600 pairs each over 4 shards:

| Variant | `CLOSE` |
| --- | --- |
| `control` | `None` (v041) |
| `cut75` | `Some((7, 20, 75, None))`: E150's `g75` without the deep step |
| `close15` | `Some((7, 20, 75, Some(15)))` |
| `close2` | `Some((7, 20, 75, Some(2)))` |

`close2` was added before the run, after a small local check: 150 turns at game turns 8
to 20 from the tests' positions, of which only 9 reached the check, all with the two best
plans within 1 point. That check is too small to rely on, but the study's section 12 also
gives a median gap of about 1 to 3 points. So `close15` may fire in nearly every turn that reaches
the check, and come out close to `g75`. `close2` fires only on the nearest ties.

- The deep step adds something: `g75` (E150) above `cut75`. The two come from different
  runs, so only a clear difference counts. Otherwise, depth is not worth the climbs' time
  in this form.
- Worth pursuing: a `close` variant at least 8 Elo above the control, its interval above 0.
  Then a confirmation on a fresh seed.
- Inconclusive: a `close` variant above the control but not clearly. Then one
  confirmation, 3,200 pairs on a fresh seed.
- Not worth pursuing: both `close` variants at or below the control. The evaluation
  becomes the next target.
- More timeouts than the control count against a variant.

## Results

Pending.
