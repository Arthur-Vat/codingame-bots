---
id: E159
date: 2026-12-17
pull_request: "none yet"
parent: ice-and-fire-v043
hypothesis: The games against the top players are decided in the few turns after the first contact (game turns 8 to 11), while still level; changing how the search looks ahead at those turns only, without taking time from the others, wins more of those fights and beats `ice-and-fire-v043`.
change: Switches in `bots/plan/src/search.rs`, active only at contact turns (`contact`: game turns `CONTACT_TURNS`, our active land touching the opponent's, a material lead of at most `CONTACT_LEAD` either way): `CONTACT_LEAN`, a deep step of its own in place of `LEAN_DEPTH` (today's search cut to a share of the turn, then candidates × replies with a climb or a whole turn search of ours at each leaf), and `CONTACT_COUNTER`, the best plans credited with part of our best cut after their worst reply; elsewhere v043.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

A study of v040-v043's CodinGame games (597 against the top 10 but zasmu, 764 against
zasmu) traced where the lost games turn:

- At the first contact (game turn 8 in almost every game) won and lost games are level:
  material lead −0.5 against −6.5, the same cells, units and army. The position then
  predicts the result barely (cross-validated AUC 0.60 against the top 10, 0.67 against
  zasmu); two turns later it does well (0.81 and 0.73).
- In the four turns after contact, in lost games, the opponent cuts our units off (17 gold
  of our units against 7 of theirs), trains more level-1 units (3.7 against our 2.4), and
  we build more towers (3.1 against 2.6 in won games); the material lead ends at −45
  against +49 in won games. The large cuts studied before come about six turns later.
- The search foresees that damage (no surprise), and a search at 10× effort keeps our
  contact plans almost unchanged: the limit is how a turn is looked at, not how long.
- E150 gave the deep step a share of every turn at game turns 7 to 20 and lost 9 to 15 Elo:
  the climbs' time is worth more than the deep step at most turns. Here only the contact
  turns change.

Local games against v043 (80 each, seed 21): `cc` +26 [−30, +84], `ct` +9 [−29, +47],
`cnt` −9 [−66, +48], none conclusive; no timeouts, 99% of answers within 42 ms.

## Variants

| Variant | Switches |
| --- | --- |
| `control` | all off (v043) |
| `cc` | `CONTACT_LEAN`: share 60, 3 candidates × 3 replies, one climb at each leaf |
| `ct` | `CONTACT_LEAN`: share 60, 2 × 2, a whole turn search at each leaf |
| `cnt` | `CONTACT_COUNTER` 25 |
| `ccf` | `CONTACT_LEAN`: share 100 (today's search keeps the turn), 3 × 3, a climb at each leaf |
| `cc6` | `CONTACT_LEAN`: share 60, 6 × 3, a climb at each leaf |
| `ccw` | `cc` at game turns 8 to 13 |
| `cccnt` | `cc` and `cnt` |
