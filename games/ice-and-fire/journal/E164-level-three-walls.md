---
id: E164
date: 2026-12-18
pull_request: "#497"
parent: ice-and-fire-v044
hypothesis: Counting a side's level 3s at the front also while the enemy guards its front with towers, whatever the free land, makes the bot break tower walls with level 3s during the first contact (game turns 9 to 12), where zasmu gains on us, and beats `ice-and-fire-v044`.
short: "Counting a side's level 3s at the front also while the enemy guards its front with towers makes the bot break tower walls during the first contact and beats `ice-and-fire-v044`"
change: "`L3_OWN_WALL` and `L3_ENEMY_WALL` in `bots/plan/src/eval.rs`: E163's term for our level 3s also counts while the enemy has at least `L3_OWN_WALL` towers on or next to its front cells, and for the enemy's while we have at least `L3_ENEMY_WALL`; `None` for both is v044."
release: none
sprt: not run: level or below in local games
elo: none
pairs: none
full_time: none
screening: "level or below in local games (w1 +1.7 and −1.7, w2 −8.7 and +6.9, w1b −15.6 and −17.4, w2b +8.7 and −15.6, the control +6.9 and −1.7; 200 pairs each on seeds 71 and 81)"
decision: dropped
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

## Result

Local games against `ice-and-fire-v044`, 200 pairs (400 games) each on the
maps of seeds 71 and 81, two jobs, CodinGame's limits with a tolerance of
20 ms; no fault on either side.

| Variant | Seed 71 | Seed 81 | Our level 3s at the front, game turns 9 to 12 | Level-3 trainings a turn, game turns 9 to 12 |
| --- | --- | --- | ---: | ---: |
| `ctl164` | +6.9 [−13.5, +27.4] | −1.7 [−19.4, +16.0] | 0.032 | 0.090 |
| `w1` | +1.7 [−22.6, +26.1] | −1.7 [−25.1, +21.6] | 0.052 | 0.109 |
| `w2` | −8.7 [−31.6, +14.1] | +6.9 [−16.6, +30.6] | 0.037 | 0.099 |
| `w1b` | −15.6 [−44.5, +13.0] | −17.4 [−39.5, +4.6] | 0.056 | 0.109 |
| `w2b` | +8.7 [−15.6, +33.1] | −15.6 [−36.4, +5.0] | 0.043 | 0.101 |

The wall gate does what it was meant to (up to 60% more of our level 3s at
the front at game turns 9 to 12) but gains nothing against v044, and
counting the enemy's level 3s too (`w1b`) loses on both seeds. v044 builds
towers as v043 did, nearly twice as often as zasmu, so these games are not
the opponent the study was about; but no variant shows a gain worth a
GitHub screening. Not screened on GitHub. Dropped. The code stays reachable on `claude/archive` (ADR 0065).
