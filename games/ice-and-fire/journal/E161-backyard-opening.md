---
id: E161
date: 2026-12-17
pull_request: "none yet"
parent: ice-and-fire-v043
hypothesis: An opening that, among its plans with the most land, keeps fewer backyard gaps (neutral cells next to our land and far from the enemy) reaches the contact with a filled land, as the games that we win do, and beats `ice-and-fire-v043`.
change: "`BACKYARD_MODE` in `opening/src/solo.rs`: the opening's `Order::Frontier` key counts the backyard gaps, the neutral cells of the map next to our active land and at least `BACKYARD_STEPS` (5) steps from the enemy's active land when the plan is made: after the frontier distance (1), before it (2), or against land, `BACKYARD_TRADE` times the active cells less the gaps (3); 0 is v043."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The owner (2026-12-17) asked whether a more harmonious shape of our land would make us
more efficient at the contact, and whether our units conquer enough new cells. A study of
the boards of 1,361 CodinGame games of v040 to v043 against the top 10 (597 against the
others, 764 against zasmu; scratch scripts, not kept) found:

- Before the contact (game turns 1 to 6) our units take a new cell nearly every turn (4
  to 6% of unit-turns idle, as the top players), and our cells, units and gold match the
  other top players'; zasmu leads by 0.3 to 1.5 cells at turns 7 to 9.
- Compactness alone (perimeter, thin cells, joints, holes, salients, the cells one
  capture cuts off) does not move the material lead at turn 9.
- The backyard gaps at turn 6 do: having more of them than the opponent goes with losing
  against both groups (about −0.2 to −0.3 in log-odds per standard deviation, with the
  material at turn 6, 9 or 12 held, in 5 of 6 subsets of the games). Half of their
  variation comes from the map, and they rise with how far forward we push, so only an
  experiment can tell whether filling them helps.
- After the contact we take the free land only we can reach more slowly than the
  opponents (about 45 to 50% of it within four turns, against 55 to 60%).

The search's attempts at valuing far or sealed land from game turn 7 lost (E094, E096,
E097, E123): they drew units from the front. This entry acts in the opening only (game
turns 1 to 6), as a rank among its plans, where land still comes first.

## Variants

Played locally against `ice-and-fire-v043`, 200 pairs each on the maps of seed 31.

| Variant | `BACKYARD_MODE` | Key of `Order::Frontier` |
| --- | --- | --- |
| `control` | 0 | cells, frontier distance, sum (v043) |
| `by1` | 1 | cells, frontier distance, fewer gaps, sum |
| `by2` | 2 | cells, fewer gaps, frontier distance, sum |
| `byt2` | 3, trade 2 | 2 × cells − gaps, frontier distance, sum |
| `byt1` | 3, trade 1 | cells − gaps, frontier distance, sum |

## Result

Pending.
