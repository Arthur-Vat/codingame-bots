---
id: E149
date: 2026-12-13
pull_request: "#483"
parent: ice-and-fire-v041
hypothesis: Not training level-1 units inside our land, far from the front with little to take nearby, saves gold for the front and beats `ice-and-fire-v041`.
short: "Not training level-1 units inside our land, far from the front with little to take nearby, saves gold for the front and beats `ice-and-fire-v041`"
change: The action generator no longer offers a level-1 training on a cell inside our land (`actions::inside`), unless a mine spot that is not ours lies within 3 steps.
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "level in screening (d3 +0.2, d4 +1.7, control −2.8; 1,600 pairs); such trainings are rare, about 0.5 a game"
decision: dropped
cg_rank: none
---

## Why

The owner (2026-12-13) asked about units trained inside our territory, potentially far from
the front, that cannot claim much land, leaving out the units trained on a mine spot or that
take one soon after. In 2,365 of v041's CodinGame games against zasmu (test games of the
collection, 62 exact copies left out; replayed with our engine), a training is counted as
inside when it is not on enemy land, at least 3 steps from enemy land, with at least 2 of our
cells next to it and at most 3 neutral cells within 3 steps, and its unit takes no mine spot
within its next 3 turns:

| Per game | us | zasmu |
|---|---|---|
| Such trainings, as red | 0.52 [0.49, 0.54] | 0.29 [0.17, 0.43] (58 games) |
| Such trainings, as blue | 0.38 [0.21, 0.55] (58 games) | 0.40 [0.35, 0.45] |
| Of those, units taking at most 2 cells in their life, red | 0.26 [0.24, 0.28] | 0.19 [0.09, 0.29] |
| Of those, units taking at most 2 cells in their life, blue | 0.21 [0.09, 0.36] | 0.28 [0.24, 0.33] |

All of ours are level 1, mostly between game turns 14 and 19 (quartiles 14, 16, 19). Each
costs 10 gold and 1 a turn while the cell gives 1 a turn back. Observational, so no causal
claim: some of these units later walk to the front (2.5 moves on average; 39% are killed).

## Change

`actions::inside` (E149): a level-1 training is not offered on a cell that is not the enemy's,
has at least 2 of our cells next to it, has no enemy cell within `INSIDE - 1` steps, has at most
`INSIDE_ROOM` (3) neutral cells within `INSIDE_RANGE` (3) steps, and has no mine spot that is not
ours within those steps (the cell included). Steps go over valid cells. Off in v041
(`INSIDE` 0). By construction the rule never touches a cell within 2 steps of enemy land, so
the front's trainings, the cuts and the other macro actions are unchanged (the owner asked
that the front not get weaker).

## Screening

Variants against `ice-and-fire-v041`: control (`INSIDE` 0), d3 (3), d4 (4).
Run [49119440360](https://github.com/Arthur-Vat/codingame-bots/actions/runs/49119440360):
1,600 pairs per variant over 4 shards, at CodinGame's speed and real limit, on the run's own
maps.

| Variant | Elo over ice-and-fire-v041 [95%] | Faults (timeouts/crashes/invalid) |
|---|---|---|
| control | -2.8 [-10.2, +4.6] | 0/0/0 |
| d3 | +0.2 [-7.8, +8.3] | 1/0/0 |
| d4 | +1.7 [-6.2, +9.7] | 0/0/0 |

Both variants are within noise of the control and of v041: no gain or loss larger than about 8 Elo shows.
The rule leaves fewer than one training a game to change (about 0.5 a game in the study), so an
effect, if any, is likely smaller than this screening can see.

## Decision

Dropped by the owner in a form on 2026-12-13, after the screening: neither variant is above
noise, and the rule changes fewer than one training a game, so a real effect would likely be
too small for a screening or an SPRT to show.

What was learned:
- Such trainings are rare for both bots (about 0.5 a game for us, 0.3 to 0.4 for zasmu), and
  only about half of their units take at most 2 cells in their life.
- Leaving them out costs nothing measurable either: the front's trainings are untouched by
  construction, and the screening shows no loss.

The code (`actions::inside` and its test, off, and each variant as a commit: d3 at
`db8acffa2`, d4 at `b51416949`) stays on the branch
`claude/ice-and-fire-e149-inside-trainings`. It is archived once this entry is merged
(ADR 0065).
