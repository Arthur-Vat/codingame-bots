---
id: E148
date: 2026-12-05
pull_request: "#471"
parent: ice-and-fire-v041
hypothesis: The mine spot next to our HQ ((1, 0) for red, (10, 11) for blue) is still neutral at game turn 8 in about a third of v041's sides, and the search rarely takes it later; claiming it early, unless the game is already decided, gives a safe mine and beats ice-and-fire-v041.
short: "Claiming the mine spot next to our HQ in the first ten game turns, unless the game is already decided, gives a safe mine and beats `ice-and-fire-v041`"
change: "A rule before the search (`mines::home`), on the turn the bot plays only, from game turn `HOME_FROM` to `HOME_UNTIL`: while the spot next to our HQ is neutral, a level-1 unit is trained on it first, the search planning the rest of the turn; with `HOME_MINE`, the mine is also built on it once it is ours, active and empty. Nothing when the game is decided (`mines::decided`: either side leads by more than `HOME_MARGIN` = 8 active cells, or either can pay its chain to the other's HQ with its gold plus its income) or a lethal chain exists. Variants: game turns 1 to 10, 1 to 10 with the mine, 7 to 10 (after the opening), and a control with the rule off."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: "level in seven screenings (claim added to the chosen plan: margin 15 +1.3, 30 −1.3, always −0.2; controls −8.9 to +3.0; 1,600 pairs each); the claim plays as intended on chosen positions, and the search already builds the mine on most spots it takes"
decision: dropped
cg_rank: none
---

## Why

Asked by the owner on 2026-12-05, after the positions of
[E147](https://github.com/Arthur-Vat/codingame-bots/tree/claude/ice-and-fire-e147-spot-value)
(not merged when this entry was written): "Try to take it in the first 10
turns, unless we are clearly winning or losing". In 200 games of a
spot-valuing variant against v040, the spot next to our HQ was ours by game
turn 8 on 67% of the sides and had a mine by game turn 12 on 59%; on 70 of
the 400 sides it was never ours. These counts describe those games only;
they do not say that a missing mine cost the games.

E146 and E147 tried to make the search want the spots, through the
level-1 cap and the evaluation, and came out level or worse. E148 takes this
one spot by rule instead, without changing what the search values.

## Screening

Run 47535155947 on GitHub: 1,600 pairs per variant against
`ice-and-fire-v041`, 2 shards, the run's own maps.

| Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|
| control (rule off) | −4.8 [−12.2, +2.6] |
| t10 (game turns 1 to 10) | −17.0 [−28.4, −5.6] |
| t10m (the same, and the mine) | −88.7 [−101.4, −76.3] |
| s10 (game turns 7 to 10) | −34.2 [−44.3, −24.2] |

Every variant is below the control, t10 and s10 by about 12 and 29 Elo,
t10m by about 84. No faults beyond one timeout of s10 and two of v041's.

In 10 local pairs of t10 against v041 before the run, t10 trained on its
spot at its first turn in all 20 games; v041 did the same at its first turn
as red in all ten games and as blue in none. So t10 changes v041's play
mostly as blue and in the turns after the opening, where s10, which acts
there alone, loses more than t10. Building the mine within the first ten
turns (t10m) costs far more. These are results of the variants as a whole;
they do not tell which turns or positions lose.

## Second round: only with spare gold

The owner, 2026-12-05, after the first round: "Retry only with spare
gold". The rule now acts after the search (`mines::HOME_SPARE`,
`mines::home_after`): the search plans the turn as v041 does, and when its
plan leaves at least `HOME_SPARE` gold unspent and the spot next to our HQ
is still neutral, the level-1 training on the spot is added at the end of
the plan; the plan itself is unchanged. Same window (game turns 1 to 10)
and the same test of a decided game, made in the state after the plan.
Variants: `HOME_SPARE` 10 (any gold left that pays the training), 20 and
30, and a control with the rule off.

Run 47536911365 on GitHub: 1,600 pairs per variant against
`ice-and-fire-v041`, 2 shards, the run's own maps.

| Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|
| control2 (rule off) | +3.0 [−5.2, +11.3] |
| a10 (10 gold left) | −34.6 [−44.7, −24.6] |
| a20 (20 gold left) | +2.8 [−5.4, +11.0] |
| a30 (30 gold left) | −3.3 [−11.6, +5.1] |

Claiming with any gold the plan leaves (a10) loses about 38 Elo against the
control; with 20 or 30 left, the variants are level with it. The variants
differ in how often they act as well as in when, so this does not tell
whether a20 and a30 are level because the claim is harmless with that
gold or because it rarely happens.

## Third round: not when the opponent could outspend us

The owner, 2026-12-05: "if the opponent is stacking money we may not want
to get a mine spot in a deterministic way and not taking into account that
we could need this extra gold to defend next". `mines::HOME_GUARD` adds to
the second round's rule: the spot is left when the opponent's gold plus its
income is at least the gold we keep after the claim. Variants, chosen by
the owner before the second round's results: the guard with `HOME_SPARE`
10 and 20, and a control with the rule off.

Run 47538156150 on GitHub: 1,600 pairs per variant against
`ice-and-fire-v041`, 2 shards, the run's own maps.

| Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|
| control3 (rule off) | −8.9 [−17.1, −0.8] |
| a10g (10 gold left, the guard) | −8.7 [−16.5, −0.9] |
| a20g (20 gold left, the guard) | −4.6 [−12.9, +3.8] |

With the guard, both variants are level with their control: a10g, which
lost about 38 Elo without it in the second round, now plays as the control
does. No variant of the three rounds beats its control. The controls
themselves, the same bot as v041, range from −8.9 to +3.0: differences
below about 12 Elo between two screenings are within that noise.

## On specific games

A quick look, asked by the owner after the third round: 5 local pairs of
v041, a10, a20, a10g and a20g each against v041, on the same 10 maps (seed
9148), replayed to read each side's gold before and after its plan and the
opponent's gold and income at game turns 1 to 12. Ten games: they show how
the rule acts, not how often across maps.

- As red, every bot trains on (1, 0) at game turn 1 (the opening's first
  turn), so the rule never acts for red.
- As blue, v041 does not own (10, 11) by game turn 12 on 3 of the 5 maps.
- The plans of game turns 1 to 10 leave 0 to 14 gold, so a20, a10g and a20g
  never acted in these games, and played turns 1 to 12 exactly as v041
  did: being level with the control there means acting rarely, not a
  harmless claim.
- a10 acted twice, both as blue at game turn 6, where v041's plan kept 13
  gold and spent 25 of its 28 at turn 7. a10 claimed with 10 of the 13, so
  it had 18 at turn 7 instead of 28. v041 won both of these games and a10
  lost both; two games prove nothing, but they show the gold the plan kept
  was being saved for the next turn. The guard blocks this case (blue
  holds 7 gold with 13 of income against our 3 kept).

## Fourth round: later, with the guard

The owner, 2026-12-05, after the quick look, chose to try later turns.
Replaying the same 10 games up to game turn 20 for blue: the plans leave
at most about 20 gold through game turn 14, the guard first allows a claim
at game turn 15 in a game blue was already winning, and no unit of ours
stood idle next to the spot (a claim that would cost no gold). Blue misses
the spot because it starts owning (11, 10) as well as its HQ (RULES.md,
"Start of the game"): its opening trains at (10, 10) and (9, 10) or
(10, 9) and never needs the corner (10, 11), while red goes through (1, 0)
at its first turn.

The second round's rule with the guard, from game turn 11: `HOME_FROM` 11,
`HOME_GUARD` on, the test of a decided game kept. Variants: game turns 11
to 20 with `HOME_SPARE` 20 (l20) and with 10 (l20s10), game turns 11 to 15
with 20 (l15), and a control with the rule off.

Run 47540740083 on GitHub: 1,600 pairs per variant against
`ice-and-fire-v041`, 2 shards, the run's own maps.

| Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|
| control4 (rule off) | −2.4 [−10.6, +5.9] |
| l20 (game turns 11 to 20, 20 gold left) | −4.6 [−12.8, +3.7] |
| l20s10 (game turns 11 to 20, 10 gold left) | −0.7 [−9.1, +7.8] |
| l15 (game turns 11 to 15, 20 gold left) | −1.1 [−9.5, +7.3] |

All three are level with the control.

## Fifth round: the safe spots near our HQ

The owner, 2026-12-05, while the fourth round ran: "It shouldn't be only
the spot next to the HQ, also spots that are close to our HQ and not
exposed". `mines::HOME_NEAR`: the rule claims, in place of the spot next to
our HQ, the neutral mine spot nearest our HQ (Manhattan distance) within
`HOME_NEAR`, next to our active cells (trainable now) and out of the
enemy's reach at its next turn (`eval::reach`): `mines::near_safe_spot`.
The rest is the fourth round's: after the plan, with `HOME_SPARE` gold
left, the guard, and nothing in a decided game. Variants, game turns 1 to
20: within 4 (n4) and 6 (n6) with 20 gold left, within 6 with 10 left
(n6s10), and a control with the rule off.

Run 47541666241 on GitHub: 1,600 pairs per variant against
`ice-and-fire-v041`, 2 shards, the run's own maps.

| Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|
| control5 (rule off) | +1.7 [−6.3, +9.7] |
| n4 (within 4, 20 gold left) | +0.9 [−7.6, +9.4] |
| n6 (within 6, 20 gold left) | −8.5 [−16.7, −0.2] |
| n6s10 (within 6, 10 gold left) | −0.9 [−9.3, +7.6] |

All level with the control, n6 a little below.

## On CodinGame's games

Asked by the owner after the fourth round: v041's 77 games of the
collection (all against zasmu, data branch commit b1af48f00), every ply of
ours from game turn 1 to 20, the answer we played applied (scratch mode
`homecheck` of the plan bot, on a bank from `codingame-judge --bank`). A
safe free mine spot within 6 of our HQ (neutral, next to our active cells,
out of the enemy's reach) was left after our answer in 559 plies of 61
games, 380 of them within 4; blue's (10, 11) in 210 plies. The rules of
the second to fifth rounds, applied to the answer played, would have
claimed in almost none of them: a20g, l20 and l20s10 in none, n4 in 2
plies, n6 and n6s10 in 5 (3 games). Our answer left under 10 gold in 435
of the 559 plies and 10 to 19 in 63; 114 counted as decided (mostly a side
able to pay its chain to the other HQ within a turn); the guard stopped
22. So the later rounds' rules are level because they hardly act, not
because a claim costs nothing; the first round's rule, which made room for
the claim before the search, lost.

## Sixth round: the claim inside the search

The owner, 2026-12-05, after the look at CodinGame's games: "Put the claim
inside the search". `mines::HOME_SEARCH`: on the turn the bot plays, when
the fifth round's spot exists (within `HOME_NEAR` = 6 of our HQ, neutral,
next to our active cells, out of the enemy's reach) and the game is not
decided, one climb starts with the training on it (after the strategic
one, if any), and in the final choice a plan that holds that training
scores `HOME_SEARCH` more: it is played when it scores within that margin
of the best plan without it. The search's own model of the opponent's
replies weighs the gold it spends. The opening (game turns 1 to 6) is
unchanged; the window is game turns 1 to 20, so 7 to 20 in effect.
Variants: margin 0 (the claim's climb alone), 15 and 30, and a control with
the rule off.

Locally, 5 pairs of margin 30 against v041 on the 10 maps of the quick
look (seed 9148): blue took (10, 11) at game turns 16, 13 and 9 in the
three games where v041 never owned it, its mine following two to three
turns later; red's games were unchanged there.

Run 47543299443 on GitHub: 1,600 pairs per variant against
`ice-and-fire-v041`, 2 shards, the run's own maps.

| Variant | Elo over ice-and-fire-v041 [95%] |
|---|---|
| control6 (rule off) | −1.7 [−9.9, +6.4] |
| m0 (the claim's climb, no margin) | −5.0 [−14.9, +4.9] |
| m15 (margin 15) | −4.1 [−14.2, +5.9] |
| m30 (margin 30) | −17.8 [−28.6, −7.1] |

m0 and m15 are level with the control; m30 is about 16 below it.

## How the sixth round's bots play where gold is spare

Asked by the owner: in CodinGame's games of v038 to v041 (1,116 games of the
collection), the plies of game turns 7 to 20 where a safe spot within 6 of
our HQ was left free with 20 gold or more after the answer played, the game
not decided and no lethal chain: 432 plies, 160 drawn at random (seed 148).
Each of control6, m0, m15 and m30 searched each position with 600 tries
(the plan bot's `judge` mode). control6 trained on the spot in 2 of the
160, m0 in 3, m15 in 13 and m30 in 35. Where m15 or m30 claimed, the rest
of its plan compared with control6's:

| | m15 | m30 |
|---|---|---|
| control6's plan and the claim | 7 | 10 |
| the same purchases, other moves | 4 | 12 |
| the claim in place of a mine | 1 | 9 |
| the claim in place of a tower | 0 | 2 |
| the claim in place of a training | 1 | 1 |
| the claim and more trainings | 0 | 1 |

control6 builds a mine in 85 of the 160 positions, and its plans without a
mine keep 20 gold or more in 66 of 75: the search holds spare gold on
purpose. With a margin of 30, the claim replaced a mine the control would
have built in 9 of 35 claims, which is not what the owner asked for (the
spot is wanted for a mine later); these are positions, not a measure of
what they cost in games.

## Seventh round: the claim as an addition only

The owner, 2026-12-05: "Claim only as an addition". `mines::HOME_ADDITION`:
the sixth round's margin goes only to a plan that buys at least the mines
and towers of the best plan without the claim. On the same 160 positions
(600 tries), against control6's plans:

| | m15 | m15 with the condition | m30 | m30 with the condition |
|---|---|---|---|---|
| claims | 13 | 12 | 35 | 25 |
| control6's plan and the claim | 7 | 7 | 10 | 10 |
| the same purchases, other moves | 4 | 4 | 12 | 12 |
| the claim in place of a mine | 1 | 0 | 9 | 0 |
| the claim in place of a tower | 0 | 0 | 2 | 0 |
| the claim in place of a training | 1 | 1 | 1 | 2 |
| the claim and more trainings | 0 | 0 | 1 | 1 |

The code change that computes the margin after the scores, needed for the
condition, plays as before without it: m30 rebuilt chose the same plans on
all 160 positions.

On the 272 other positions of the 432 (held out: not used to design the
condition), the rates held: control6 claimed in 1 (0.4%), m15 with the
condition in 24 (8.8%), m30 with it in 36 (13.2%). Of m30's 36, 3 bought
fewer mines or towers than control6's plan: the condition compares with the
variant's own best plan, not with the control's, and two searches differ.

## Eighth round: the closest spot, on positions the owner chose

The owner, 2026-12-05, chose where a claim is relevant: "It can be farther
than 6, but should be the closest unclaimed spot", at least 30 gold left by
the move played, no condition on the opponent, turns 7 to 20.
`mines::HOME_CLOSEST`: the target is the neutral mine spot closest to our HQ
at any distance (`mines::closest_spot`), when we can train on it and the enemy
cannot take it at its next turn; no claim otherwise, even if a farther spot
is free.

The check, written before it was run:

- **Positions.** From our CodinGame games with v038 to v041 (the collection
  at b1af48f00), the plies of turns 7 to 20 where the game is not decided
  (`mines::decided`), no lethal chain exists, the closest neutral spot is
  safe and next to our land after the move played, and that move left 30
  gold or more: 330 plies of 169 games, all of them used. As
  counter-examples, 165 plies drawn with seed 148 from the 3,177 that meet
  the same conditions but where the move played left less than 30 gold.
- **Bots.** control (the switches off: v041's play), c15a and c30a
  (`HOME_CLOSEST`, turns 7 to 20, the claim in the search with a margin of
  15 or 30, as an addition only).
- **Measures**, against control's plan on the same position, 600 tries:
  the share of positions where the bot trains on the closest spot; among
  those claims, how many keep control's plan unchanged, how many keep its
  purchases with other moves, how many buy fewer mines or towers (none
  expected); the same on the counter-examples, where claims should be rare
  and never in place of a mine or tower; the same again at 300 tries, to see
  whether the rates hold with less search.
- **What it does not show.** Whether a claim is the better move, or what it
  is worth in games: the screening judges that.

Results (600 tries; 300 tries in brackets). "Claims" are positions where
the bot trains on the closest spot; the other rows split them against
control's plan on the same position.

| | control | c15a | c30a |
|---|---|---|---|
| claims, of 330 positions | 2 (2) | 25 (20) | 45 (37) |
| control's plan and the claim | – | 15 (10) | 18 (12) |
| control's purchases, other moves | – | 7 (4) | 19 (11) |
| fewer mines or towers than control | – | 0 (4) | 2 (6) |
| claims, of 165 counter-examples | 1 (1) | 9 (7) | 15 (18) |

- On the chosen positions, c15a claims in 7.6% and c30a in 13.6%. The
  search keeps declining the claim in the others, even with 30 gold or more
  left.
- The rule that keeps mines and towers held at 600 tries for c15a. It did
  not hold for c30a, nor for either at 300 tries. It compares with the
  variant's own best plan, so a search with less time gets it wrong more
  often.
- On the counter-examples (less than 30 gold left by the move played), the
  claims mostly take the place of a training. Of c30a's 15:
  - 10 drop a level-1 or level-2 unit;
  - 2 drop a level-2 unit for a mine and the claim;
  - 3 cost nothing.

  The rule protects mines and towers, not units, and has no gold condition.

A correction: a mine costs 15 gold, whatever the number of mines owned
(`RULES.md`, "BUILD MINE x y and BUILD TOWER x y"). A form of this round
said 20 plus 4 a mine, which was wrong. The owner's 30 gold still pays for
the training (10) and a mine next turn (15).

## Ninth round: ways to claim better

The owner, 2026-12-05: "Could you first improve the variants to claim
better? Propose various subtle approaches". He chose all six proposed,
each to go through the position check before any screening. Each has a
switch that is off by default, and acts in game turns 7 to 20
(`mines::claim_window`) on `mines::closest_spot`:

1. `mines::CLAIM_APPEND`, the claim added to the chosen plan. After the
   final choice, the plan with the claim at its end is scored as the search
   scores a plan, replies included, and played if it scores within the
   margin. A training must leave 30 gold (`mines::CLAIM_KEEP`). The claim
   cannot take the place of anything.
2. `eval::PRESSURE_FLOOR`, a floor for the pressure term. Each side's
   shortfall for an attack on the enemy HQ counts only down to minus the
   floor, not 200. E147 found this term the largest part of the gap (6.4 of
   21).
3. `search::MINE_NEXT`, a set credit, at the root as E145's, for a plan
   that takes the spot (neutral at the root, ours and safe at the plan's
   end) while its gold and income pay for a mine there next turn.
4. `mines::CLAIM_MOVE`, with approach 1: the claim by moving an idle unit
   next to the spot (no enemy cell within two steps), at no cost, before a
   training.
5. `eval::SPOT_CAP_FREE`, with approach 2: a level-1 unit on a mine spot
   does not count in the level-1 cap (E141). The cap was 4.7 of the 21.
6. `search::MINE_NEXT_WORTH`: approach 3's credit is instead what the
   evaluation would gain from the mine less its 15 gold (`eval::mine_worth`),
   as if it were built next turn.

The check, written before it was run:

- **Positions.** The eighth round's 330. They were not used to set any of
  these approaches or their values. Counter-examples: 165 fresh plies drawn
  with seed 149 from the 3,177 where the move played left less than 30 gold,
  none of them among the eighth round's 165.
- **Bots** (one value each, set before the check, not tuned):
  - control9 (all off);
  - a15 (1, margin 15);
  - p50 (2, floor 50);
  - a15p50 (1 and 2);
  - a15m (1 and 4);
  - k10 (3, credit 10);
  - kw (6);
  - p50f (2 and 5).
- **Measures**, against control9's plan on the same position, at 600 tries
  and again at 300:
  - the share of positions where the bot claims the closest spot, by a
    training or by a move with the spot as its target;
  - among those claims, how many keep control9's plan unchanged, how many
    keep its purchases, and how many buy fewer mines, towers or other
    trainings;
  - the same on the counter-examples, where a claim should never cost a
    unit, a mine or a tower;
  - for approaches 2, 3, 5 and 6, which change the evaluation, how often
    the plan differs from control9's without a claim. That is a side
    effect, and only the screening can say whether it hurts.
- **What it does not show.** Whether a claim is the better move, or what
  it is worth in games: the screening judges that.

Results. At 600 tries; 300 tries in brackets. A claim is a training or a
move onto the closest spot. "Differs" counts the positions without a claim
where the plan differs from control9's: the side effect of a change to the
evaluation.

| | claims of 330 | control9's plan and the claim | fewer purchases than control9 | differs | claims of 165 counter-examples | fewer purchases there |
|---|---|---|---|---|---|---|
| control9 | 7 (9) | – | – | – | 5 (4) | – |
| a15 | 50 (55) | 42 (45) | 2 (2) | 0 (0) | 7 (6) | 2 (0) |
| a15m | 60 (65) | 52 (55) | 2 (2) | 0 (0) | 8 (7) | 2 (0) |
| p50 | 16 (9) | 1 (1) | 4 (2) | 194 (187) | 7 (4) | 4 (3) |
| a15p50 | 57 (54) | 19 (18) | 12 (9) | 171 (159) | 8 (5) | 4 (3) |
| k10 | 54 (50) | 21 (21) | 8 (6) | 8 (10) | 23 (22) | 5 (4) |
| kw | 62 (60) | 25 (23) | 14 (9) | 12 (10) | 24 (26) | 4 (5) |
| p50f | 25 (23) | 3 (3) | 4 (3) | 203 (208) | 16 (13) | 11 (10) |

- Adding the claim to the chosen plan (a15, a15m) claims the most cleanly:
  - 15% and 18% of the positions, against 2% for control9 (a15m by moving
    an idle unit in 10 more);
  - almost every claim is control9's plan with the claim added;
  - the plan is otherwise unchanged everywhere;
  - on the counter-examples, it claims barely more than control9.

  Most of the other claims counted for them are control9's own (moves
  onto the spot).
- The floor on the pressure term (p50, a15p50, p50f):
  - changes the plan in about 60% of the positions, which is much more than
    the claim;
  - claims little by itself;
  - with the cap exemption, costs purchases on the counter-examples (11).
- The credits (k10, kw):
  - claim as often as a15m, but under half of their claims are control9's
    plan with the claim;
  - claim in 14–16% of the counter-examples, where gold is short, at times
    in place of another purchase.
- The rates held at 300 tries.

## Tenth round: how often to claim

The owner, 2026-12-05: "So we should have the percentage on claimable
right?". A claim is possible, after the bot's own plan, in 103 of the 330
positions:
- the game is not decided before or after the plan;
- the closest spot is safe and next to our land;
- the plan leaves 40 gold or more, so a training leaves 30.

In the others, the plan leaves less gold (150), the game is decided (45 at
the root and 23 after the plan), or the spot is exposed or gone (9).

On these 103 (600 tries), the claim added to the plan is played:

| margin | 15 (a15) | 15 with moves (a15m) | 30 | 50 | unlimited |
|---|---|---|---|---|---|
| claims | 45 (44%) | 51 (50%) | 85 (83%) | 95 (92%) | 103 (100%) |

The search rates the claimed plan a median 16 below its own (middle half
12 to 23, 90% within 42). The approaches that change the search's scores
claim on far fewer of the 103:
- the sixth and seventh rounds' bonus in the search: 16% at 15, 31% at 30;
- k10 and kw: 27% and 28%;
- p50 and p50f: 7% and 9%;
- control9: none.

The owner chose to screen the margins 15, 30 and unlimited, with moves
(`CLAIM_APPEND` with `CLAIM_MOVE`), against a fresh control:
- a15m (618c1f0d5);
- a30m (e47e3d15b);
- aalwm (7c97fbf66, margin `i64::MAX`);
- control10 (90bb7770f).

Run [47548155616](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47548155616),
1,600 pairs, 2 shards.

| Variant | Elo over ice-and-fire-v041 [95%] |
| --- | --- |
| control10 | −4.1 [−12.2, +4.0] |
| a15m | +1.3 [−7.8, +10.4] |
| a30m | −1.3 [−9.6, +7.0] |
| aalwm | −0.2 [−8.8, +8.4] |

Faults (timeouts): control10 0 (v041 2), a15m 0 (0), a30m 3 (1), aalwm 1
(1). All three are level with v041 and with the control. Claiming the
spot whenever it is possible (aalwm) neither gains nor loses within about
9 Elo in these games.

## Does a mine follow the claim?

The owner chose, after the tenth round, to check whether the bot builds the
mine on a claimed spot. aalwm played 100 pairs against v041 in our arena
(seed 1481, time scale 0.27 with a tolerance of 6 ms as `scripts/calibrate.sh`
printed). This machine was busy: both bots timed out, aalwm in 25 games of
200 and v041 in 23, so their results are not a measure of strength. A
scratch replay (the review crate's example `mine_follow`, not committed)
followed every mine spot each bot took at game turns 7 to 20: the first
turn a mine of its own stood on it, or the turn it lost the spot.

| Spots taken at turns 7 to 20 | aalwm | v041 |
|---|---|---|
| the spot closest to its HQ | 171 | 134 |
| of them, by its move's last command (aalwm's added claim) | 70 | 28 |
| closest spot: a mine on it within 3 turns | 100 (58%) | 79 (59%) |
| closest spot: a mine on it before the game ended | 127 (74%) | 101 (75%) |
| closest spot: lost before a mine | 5 (3%) | 6 (4%) |
| closest spot: neither | 39 (23%) | 27 (20%) |
| added claims (last command): a mine before the end | 54 of 70 (77%) | 19 of 28 (68%) |

- Both bots already build the mine on most spots they take: about three in
  four before the game ends, most within three turns. aalwm's added claims
  are followed by a mine as often as the other spots it takes.
- Where no mine followed, aalwm had a median 18 gold after the turn it took
  the spot, and v041 5.
- aalwm owned 3.1 mines on average at game turn 25 in the games where it
  took a spot, v041 3.5 in the same games. These are observations of 200
  games, not causes.

So a variant that adds the mine after the claim has little room: the search
already builds it in most games.

## Decision

Dropped by the owner in a form on 2026-12-09, after the check of the mines
that follow the claims. Seven screenings (rounds 1 to 6 and 10), 1,600
pairs each against `ice-and-fire-v041`, and three position checks (rounds
7 to 9) found no variant above noise:
- the rules before or after the search (rounds 1 to 5) were level or
  lower, down to −88.7 when the mine was built too;
- the claim inside the search (round 6) was level, or lower at a margin
  of 30; round 7 was checked on positions only;
- the claim added to the chosen plan (round 10) was level at every margin
  (a15m +1.3, a30m −1.3, claiming always −0.2);
- the controls ranged from −8.9 to +3.0.

What was learned:
- The position check shows that adding the claim to the plan the search
  chose plays exactly as intended. It claims in 44% of the claimable
  positions at a margin of 15, 83% at 30, and all of them without a limit,
  and leaves the rest of the plan unchanged.
- The search already builds the mine on about three spots in four that it
  takes. In the arena replay, aalwm had about as many mines at game turn 25
  as v041 (3.1 against 3.5, an observation), and the screening showed no
  gain.
- Changing the evaluation to make the search claim (the pressure floor,
  credits for the mine to come, the cap exemption) claims far less often
  and changes many other plans.

The code (the switches in `mines.rs`, `eval.rs` and `search.rs`, all off,
and every variant as a commit) stays on the branch
`claude/ice-and-fire-e148-home-spot`. It is archived once this entry is
merged (ADR 0065).
