---
id: E148
date: 2026-12-05
pull_request: "none yet"
parent: ice-and-fire-v041
hypothesis: The mine spot next to our HQ ((1, 0) for red, (10, 11) for blue) is still neutral at game turn 8 in about a third of v041's sides, and the search rarely takes it later; claiming it early, unless the game is already decided, gives a safe mine and beats ice-and-fire-v041.
change: "A rule before the search (`mines::home`), on the turn the bot plays only, from game turn `HOME_FROM` to `HOME_UNTIL`: while the spot next to our HQ is neutral, a level-1 unit is trained on it first, the search planning the rest of the turn; with `HOME_MINE`, the mine is also built on it once it is ours, active and empty. Nothing when the game is decided (`mines::decided`: either side leads by more than `HOME_MARGIN` = 8 active cells, or either can pay its chain to the other's HQ with its gold plus its income) or a lethal chain exists. Variants: game turns 1 to 10, 1 to 10 with the mine, 7 to 10 (after the opening), and a control with the rule off."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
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

Pending.
