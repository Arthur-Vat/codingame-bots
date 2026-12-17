---
id: E160
date: 2026-12-17
pull_request: "none yet"
parent: ice-and-fire-v043
hypothesis: At the contact turns (game turns 8 to 12) the evaluation pays a frontier tower about +10 plus 8 for each frontier cell it guards while a level-1 unit nets about −3 after its upkeep, so the search builds towers where the top players train units and loses the first fights; counting the wall less, or units more, at those turns only wins more of them and beats `ice-and-fire-v043`.
change: Switches in `bots/plan/src/eval.rs`, applied to positions at game turns `CONTACT_EVAL_TURNS` only: `CONTACT_WALL`, the tower wall's weight in place of `WALL`, and `CONTACT_ARMY`, points for each level of each active unit of a side beyond its training cost; elsewhere v043.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

The study behind E159 (v040-v043's CodinGame games) found the games decided in the four
turns after the first contact, at game turn 8, while still level. In lost games, in those
turns, we build more towers (3.1 against 2.6 in won games) and train fewer units (2.4
level-1 units against the opponent's 3.7), and the opponent cuts our units off. Our search
rates the top players' contact plays 16 to 25 points below its own, preferring towers and
mines, and a search at 10× effort keeps our plans: the preference is the evaluation's.

At one turn's horizon a frontier tower (15 gold) is worth its 10 in material and `WALL`
(8) for each frontier cell it guards, about +26 for two cells; a level-1 unit (10 gold) is
worth its 10 and costs 1 income (3 points), −3 unless it captures. The units' worth comes
over the next turns, which the search does not see.

## Variants

| Variant | Switches at game turns 8 to 12 |
| --- | --- |
| `control` | none (v043) |
| `w4` | `CONTACT_WALL` 4 |
| `w0` | `CONTACT_WALL` 0 |
| `u3` | `CONTACT_ARMY` 3 |
| `u3w4` | both `w4` and `u3` |
