---
id: E194
date: 2026-12-19
pull_request: "#498"
parent: ice-and-fire-v045
hypothesis: E185's win-first check misses the wins whose chain first takes or cuts off an enemy tower, since it prices every cell on the starting position; finding them too gives the win-first points where they are due and gains a little over E189's candidate.
short: "E185's win-first check misses the wins whose chain first takes or cuts off an enemy tower, since it prices every cell on the starting position; finding them too gives the win-first points where they are due and gains a little over E189's candidate"
change: `can_take_hq_now` also tries `chain_to`, which replans after each training and tries enemy towers as stops, when the static search finds no chain and the enemy has a tower; tests of what it returns on known positions.
release: none
sprt: not run
elo: none
pairs: none
full_time: none
screening: "−5.4 [−11.2, +0.3] over `ice-and-fire-v045` in 1,600 pairs"
decision: dropped
cg_rank: none
---

## Why

The rules review of E189's pull request (#496) found that `can_take_hq_now`
(`games/ice-and-fire/tactics/src/eval.rs`) can answer no when the side to act can win: it
prices each cell on the starting position (`cost_to_within`), so a chain that first takes a
tower, or cuts it off, and then enters the cells it protected with a cheaper unit is
overpriced. In the reviewer's position, red with 40 gold wins by `TRAIN 3 11 10; TRAIN 1 11 11`
(the tower on (11, 10) destroyed), which `chain_to` finds, while the static cost is 60. The
review found no false positive: a side's own captures never make a cell harder for it to
enter. No test pinned what the function returns on a known position.

## Change

On the branch `claude/ice-and-fire-e194-tower-wins`, from E189's candidate
(`ice-and-fire-v045`): when the static search finds no chain within the gold and the enemy
owns a tower, `can_take_hq_now` also asks `chain_to` (trainings only; the static search keeps
the moves of units that may still step first). Tests pin the reviewer's tower position
(true at 40 gold), a chain that needs a unit's move first (true at 20 gold, false at 19),
the seat not to act (false) and the pre-filter's boundary.

## Result

Run 50506364189, against `ice-and-fire-v045`, 1,600 pairs on the run's own maps in two
shards, no faults: −5.4 [−11.2, +0.3]. No gain. A likely reading, not checked: the positions
where the static price misses a win through a tower are rare, or won a turn later anyway; the
slight loss is within the noise (whether the extra `chain_to` calls
cost search time was not measured). Dropped; the change and its tests stay on this branch,
reachable on `claude/archive` once it is archived (ADR 0065). The branch also holds 8283837eb,
which only moves `WIN_FIRST`'s comment next to its constant in the plan bot's evaluation; it
waits for the next release.
