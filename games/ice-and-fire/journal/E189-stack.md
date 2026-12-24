---
id: E189
date: 2026-12-19
pull_request: "#496"
parent: ice-and-fire-v044
hypothesis: The changes that held up in screening since v044 (E182's exact speed-ups, E185's win-first check and the steps found by the designs E186 and E187), taken together, add up to a bot well above `ice-and-fire-v044`, about 40 Elo or more.
short: "The changes that held up in screening since v044 (E182's exact speed-ups, E185's win-first check and the steps found by the designs E186 and E187), taken together, add up to a bot well above `ice-and-fire-v044`, about 40 Elo or more"
change: The plan bot carries E182's speed-ups, E176's separate weights for game turns 5 to 15 (at v044's weights), E185's win-first check at 1,000 points, E188's fifteen opening and level-1 constants at their low corner and E190's step on ten inner constants (the variant `loi`).
release: ice-and-fire-v045
sprt: accepted
elo: +28.5 [+11.7, +45.5]
pairs: 720
full_time: +28.5 [+11.7, +45.5]
screening: "SPRT on #496 at `80b8dce`; `loi`; screening: loi +58.1 [+46.8, +69.5], i10 +49.8, tahloi +41.9, tahi +37.5, 1,600 pairs each"
decision: promoted (#496)
cg_rank: "Legend, 2nd of 104 (2nd of 955 overall), score 34.02 (leader 37.39), ranking ended 2026-12-19: submitted through the API on the owner's approval after its SPRT, after 3 test games won against the default bot (submission 42044133, SHA-256 c40a3690fef826b6c7b745a1732ede024575d0ec6063f62b8a50d4682e134585); 116 of its 160 ranking games won and 44 lost, none lost to a timeout of ours"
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

### Second look at `b` and `tah`

[Run 50482715310](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50482715310), 1,600
pairs each over 4 shards, fresh maps, no faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E189 | b (1,600 pairs) | +2.8 [−4.2, +9.9] |
| E189 | tah (1,600 pairs) | +25.9 [+15.1, +36.7] |

`b`'s +18.7 did not hold (+2.8 here, as E182 and E185 alone suggested); `tah` held.

### Second round: E188's opening

[Run 50483919178](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50483919178), 800
pairs a variant, the run's own maps, no faults. `h6` and `h5` hand over to the search at game
turn 6 or 5 (7 in v044); `s` adds a shorter opening horizon (16) and a smaller idle step (1);
`x` adds to these E188's other significant factors at their good level (`L1_OVER` 4,
`EARLY_MINE_BONUS` 4, `OPENING_CROWD` 1, `L1_FREE` 6); `h6h` takes about half of `x`'s steps;
`lo` sets every factor of E188 at its low level (o17's corner).

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E189 | b | +2.2 [−7.5, +11.8] |
| E189 | h6 | −12.2 [−27.0, +2.7] |
| E189 | h5 | −26.5 [−42.8, −10.4] |
| E189 | h6s | −2.2 [−17.8, +13.5] |
| E189 | h6x | +11.7 [−4.1, +27.6] |
| E189 | h5x | +8.7 [−7.3, +24.7] |
| E189 | lo | +17.8 [+2.4, +33.3] |
| E189 | h6h | +13.5 [−1.7, +28.7] |

### Third round: E190's inner constants

[Run 50495584105](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50495584105), 800
pairs a variant, the run's own maps, no faults. `i` sets the ten significant factors of E190
at their good level (`SHAPE_NEAR` 2, `MINE_EXPOSED_SHARE` 60, `STUCK_FROM` 7,
`THREAT_QUARTERS` 6, `STUCK_CAP` 2, `HQ_MARGIN_HALVES` 3, `IDLE_CAP` 3, `SOFT_SHARE` 0.7,
`L3_OWN_FROM` 45, `STUCK_STEP` 1), `i5` the first five; `lo7` is `lo` handing over at turn 7.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E189 | tah | +16.1 [+1.7, +30.5] |
| E189 | i10 | +36.6 [+21.6, +51.8] |
| E189 | tahi | +41.0 [+25.6, +56.6] |
| E189 | tahi5 | +33.5 [+18.3, +48.9] |
| E189 | tahlo | +28.7 [+12.9, +44.7] |
| E189 | tahloi | +42.3 [+27.0, +57.8] |
| E189 | loi | +37.9 [+22.2, +53.8] |
| E189 | lo7i | +14.3 [−1.5, +30.3] |

E190's step is the largest gain so far, alone (`i10`) and with the others. `tahloi`, `tahi`,
`loi` and `i10` are screened again on fresh maps, 1,600 pairs each; one run of 800 pairs has
often given back part of its gain.

### Fresh maps for the four best

[Run 50497016791](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50497016791), 1,600
pairs each over 4 shards, fresh maps, no faults.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E189 | loi (1,600 pairs) | +58.1 [+46.8, +69.5] |
| E189 | i10 (1,600 pairs) | +49.8 [+39.1, +60.7] |
| E189 | tahloi (1,600 pairs) | +41.9 [+30.7, +53.2] |
| E189 | tahi (1,600 pairs) | +37.5 [+26.9, +48.1] |

All four held. Over both runs (2,400 pairs, the estimates weighted by pairs), `loi` is about
+51, `i10` +45, `tahloi` +42 and `tahi` +39: E186's and E187's step (`tah`) adds nothing once
E190's step is in, and E188's corner (`lo`) adds a little to it. `loi` is the highest of the
four on fresh maps, so its +58.1 likely overstates it somewhat (the best of four estimates);
the SPRT, on maps of its own, judges.

### A further step of E190's factors

[Run 50498138322](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50498138322), 800
pairs a variant, the run's own maps, no faults, made while the four best were screened again:
does a second step the same way gain more? `f1` moves the first five factors of E190's step one
more (`SHAPE_NEAR` 1, `MINE_EXPOSED_SHARE` 20, `STUCK_FROM` 5, `THREAT_QUARTERS` 7), `f2` the
other five (`STUCK_CAP` 1, `HQ_MARGIN_HALVES` 4, `IDLE_CAP` 2, `SOFT_SHARE` 0.8, `L3_OWN_FROM`
60). `x1` is `tahloi` with `f1`, `x2` with `f2`, `x3` with both; `x4` is `loi` with both.

| Experiment | Variant | Elo over ice-and-fire-v044 [95%] |
|---|---|---|
| E189 | x1 | +36.2 [+19.7, +52.8] |
| E189 | x2 | +12.6 [−2.9, +28.1] |
| E189 | x3 | +13.9 [−2.6, +30.5] |
| E189 | x4 | +2.6 [−13.3, +18.5] |

No further step gains: `f1` leaves `tahloi` where it was (+36.2 against its +42.3 and +41.9),
and `f2` costs about 30, with `loi` as with `tahloi`. E190's step lands near the best of these
directions; `loi` stays the candidate.

## Candidate

`loi`: the stack with E188's low corner and E190's step, at v044's evaluation weights and
E187's constants. The code is the variant's commit (`6d205bb6a`) with the docs of the 25
changed constants updated. Seven tests pinned the old values and now pin the new ones with
the same checks; the guide test (`the_search_plays_a_guide_that_starts_its_first_climb`) ran
on a map where blue's income could pay a chain of trainings to red's HQ, so that with
`HQ_MARGIN_HALVES` at 3 its turn became a race to defend the HQ (scores near −500,000) and not
the guide it checks; it now runs on a map with blue's land two rows farther, where its premise
(the guided cell stays ours) holds.

## SPRT

Run [50501745222](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50501745222), at
`80b8dce`, in blocks of 10 pairs over 8 calibrated runners, on the candidate's own maps:

```
ice-and-fire-v045 vs ice-and-fire-v044: 1440 games, 720 complete pairs
  ice-and-fire-v045: 779 wins, 0 draws, 661 losses (score 54.1%)
  Elo of ice-and-fire-v045 over ice-and-fire-v044: +28.5 [+11.7, +45.5] (95%, from pairs)
  pairs by ice-and-fire-v045's points (0, 1/2, 1, 3/2, 2): [130, 0, 401, 0, 189]
  ice-and-fire-v045 faults: 0 timeouts, 0 crashes, 0 invalid answers
  ice-and-fire-v044 faults: 0 timeouts, 0 crashes, 0 invalid answers
  slowest answer: ice-and-fire-v045 970.3 ms, ice-and-fire-v044 897.9 ms
SPRT elo0=0 elo1=10 alpha=0.05 beta=0.05: LLR 3.21 (bounds -2.94, 2.94) after 720 pairs
Verdict: ACCEPTED: ice-and-fire-v045 is stronger than ice-and-fire-v044
```

Accepted at +28.5, below the screenings of `loi` (+51 over 2,400 pairs, the best of four
variants and so likely high). The SPRT stops as soon as it is sure of a gain over 10 Elo, so
its interval stays wide.

The studio's test of the setup menu then had to expect `ice-and-fire-v045` first (`8ca4371`),
which ran the SPRT again on the same candidate and maps
([50505001152](https://github.com/Arthur-Vat/codingame-bots/actions/runs/50505001152)):
accepted again, +27.7 [+12.3, +43.2] after 880 pairs, 54.0%, no faults (LLR 3.70). Merged
in #496 on the owner's approval and submitted to CodinGame on the owner's request before the
merge (submission 42044133), after 3 test games won against the default bot.
