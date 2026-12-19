---
id: E189
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v044
hypothesis: The changes that held up in screening since v044 (E182's exact speed-ups, E185's win-first check and the steps found by the designs E186 and E187), taken together, add up to a bot well above `ice-and-fire-v044`, about 40 Elo or more.
change: The plan bot carries E182's speed-ups, E176's separate weights for game turns 5 to 15, E185's win-first check at 1,000 points, and the evaluation weights and search constants of the best stack variant screened here.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: not reported
---

## Why

Each change since v044 gained a little alone: E182 +3.5 [−3.8, +10.7] and E185's `w1k`
+5.9 [+0.1, +11.6] on 1,600 pairs, E172's `u75` (the unit weight at 75) +9.6 twice on 2,400
pairs. The designs E186 (evaluation weights) and E187 (search constants) found directions
that gain more: in E186's step, `T10` (gold and income weights up by a tenth in both phases,
strong units down by a tenth from game turn 16) screened +21.7 [+7.1, +36.5] on 800 pairs;
in E187, raising the climbs' cap, the level-2 discount and the cuts' length gained about
16 to 18 Elo each from low to high. The owner asked (2026-12-18) to stack the gains that
hold up until an SPRT of +40 or more is tried.

Two findings point the same way, which is why stacking them is worth trying rather than
expected to add up blindly:

- the search is limited by its caps (E117, E187): more climbs, longer cuts and a longer
  least thinking time gain, and E182's speed-ups give the time they need;
- the evaluation counts units, level 2s above all, for more than they bring against v044:
  E186 (gold and income up, strong units down), E187 (the level-2 discount and a level 2's
  upkeep turns up) and E172 (the unit weight down) agree. Several of these steps act on the
  same trade-off, so together they may overshoot: the stack screens them alone and together.

## Change

On the branch `claude/ice-and-fire-e189-stack`, from E182's branch:

- E182's exact speed-ups (the same answers as v044, about 21% faster);
- E176's switch: `PHASE_WEIGHTS` for game turns 5 to 15, at v044's weights until a step
  changes them;
- E185's win-first check, `WIN_FIRST` at 1,000 points (the variant `w1k`). Two tests of the
  bot's own terms and the analysis' copies of the evaluation (`terms`, E116's reference)
  count those points too, since their test position lets red take blue's HQ at once;
- the weights and constants of each stack variant, one commit `E189 stack variant` each.

## Screening

### First round

[Run 50480741750](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50480741750), 800 pairs
a variant over 2 shards, the run's own maps, no faults. `b` is the stack at its base values;
`t` adds E186's `T10` weights, `p` E186's `P20`, `u` the unit weight at 75 in both phases
(E172's `u75`), `a6` E187's step to the high level of its six clearest factors
(`MAX_CLIMBS` 44, `LEVEL2_DISCOUNT` 22, `CUT_LENGTH` 6, a level 2's `UPKEEP_TURNS` 4,
`MIN_THINK_US` 1,400, `L3_FRONT` 28), `ah` half that step (38, 18, 6, 4, 1,200, 24).

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E189 | b | +18.7 [+8.9, +28.5] |
| E189 | t | +9.6 [−5.2, +24.4] |
| E189 | tu | −23.1 [−38.0, −8.1] |
| E189 | p | +10.9 [−3.9, +25.7] |
| E189 | a6 | −0.9 [−15.2, +13.4] |
| E189 | ta6 | +13.9 [−0.4, +28.2] |
| E189 | tah | +16.5 [+2.4, +30.7] |
| E189 | tua6 | +1.3 [−13.7, +16.3] |

The stack alone scores best. No step of the designs adds to it here, within this run's noise
(about 7.5 Elo a variant), and the unit weight at 75 on top of `T10` costs about 30: moving
several of the terms that set the economy against the army at once overshoots, as feared.
`b` and `tah` are screened again on fresh maps.
