---
id: E164
date: 2026-12-18
pull_request: "none yet"
parent: ice-and-fire-v044
hypothesis: Counting a side's level 3s at the front also while the enemy guards its front with towers, whatever the free land, makes the bot break tower walls with level 3s during the first contact (game turns 9 to 12), where zasmu gains on us, and beats `ice-and-fire-v044`.
change: "`L3_OWN_WALL` and `L3_ENEMY_WALL` in `bots/plan/src/eval.rs`: E163's term for our level 3s also counts while the enemy has at least `L3_OWN_WALL` towers on or next to its front cells, and for the enemy's while we have at least `L3_ENEMY_WALL`; `None` for both is v044."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

Asked by the owner on 2026-12-18 ("Contact study first", then "Screen E164
locally"). In 478 CodinGame test games of v043 against zasmu (we were red in
all of them), zasmu's land grows about 1 cell a turn faster than ours at game
turns 9 to 12, though both sides claim as many neutral cells (2.9 a turn).
Per turn of each side:

| Per turn, game turns 9 to 12 | v043 | zasmu |
| --- | ---: | ---: |
| Enemy cells captured | 0.60 | 1.30 |
| of which towers or tower-guarded cells | 0.08 | 0.37 |
| of which by moving a unit already on the board | 0.20 | 0.60 |
| Enemy cells cut off | 0.46 | 0.80 |
| Towers built | 0.61 | 0.36 |
| Level-3 units on its active cells | 0.02 | 0.17 |

When one of our units can take an enemy cell by moving, we take it about as
often as zasmu does (69% and 63% of such cells); zasmu gets three times as
many such chances, mostly through its level-2 and level-3 units next to our
land. In v040 to v044's games against the top 10, our level 3s at the front
at game turns 9 to 12 go with winning, with the active cells at game turn 9
held: +2.0 in log-odds for each one on average against zasmu (p 0.008, 1,171
games), +1.5 against the others (p 0.05, 718 games); a correlation only.

E163's gate (at most 30 free cells) is open in 10% of those games at game
turn 9 and 46% at game turn 12, and opening it on the free land alone sooner
did not help (`k20`, `kN40`). Its signal study found that our level 3s pay
most against many enemy towers. This entry opens it also on the enemy's
towers at its front.

## Variants

| Variant | `L3_OWN_WALL` | `L3_ENEMY_WALL` |
| --- | --- | --- |
| `ctl164` | none | none (v044) |
| `w1` | 1 | none |
| `w2` | 2 | none |
| `w1b` | 1 | 1 |
| `w2b` | 2 | 2 |

A tower guards the front when it is on an active cell of its side that is
next to, or is, one of that side's active cells next to the enemy's active
land. The analysis mode's decomposition now calls the bot's own term rather
than a copy.
