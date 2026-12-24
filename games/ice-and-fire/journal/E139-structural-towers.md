---
id: E139
date: 2026-12-03
pull_request: "#444"
parent: ice-and-fire-v038
hypothesis: Our towers have no effect on the enemy's next turn in 11% of cases, and most of our early towers that fall are taken by a level 3 trained onto their cell, which a tower can only suffer next to an enemy active cell; dropping from the plan found the towers that do nothing at the enemy's next turn, and building towers where the enemy cannot train onto them, beats ice-and-fire-v038.
short: "Dropping the towers that do nothing at the enemy's next turn, and building towers off cells next to the enemy's active cells, beats `ice-and-fire-v038`"
change: "E139: `towers::prune` removes from the plan found each tower that neither lowers the cells the enemy can take, nor its best cut, nor raises its affordable chain to our HQ, nor covers a breakable tower (`PRUNE`); `actions::break_aware` changes the tower offers of `generate` (`BREAK_AWARE`). E139b: `towers::unbreak` moves every tower the search may play off a breakable cell, whichever source offered it, when a free neighbour leaves no more cells threatened (`BREAK_ALL`), or also offers a cover tower beside it (`BREAK_COVER`). On a branch of main (v038) with E133's review nits."
release: none
sprt: "not run: level with or below v038 in the screenings"
elo: none
pairs: none
full_time: none
screening: "level or below in screening (prune −8.7, breakaware −2.2, both −4.8, control −0.9; then breakall −0.4, breakcover −2.2, control −11.7; 800 pairs)"
decision: dropped
cg_rank: none
---

## Why

After [E138](E138-wall-own-cell.md)'s screening, the owner asked (2026-12-03)
for "a structural change ... to remove unrelevant towers (those which have
no effect for the immediate next turn), and improve other placement
regarding breaking towers". [The comparison with zasmu](../research/codingame/2026-12-03-zasmu-towers.md)
found that 11% of our towers have no effect on the enemy's next turn, and
that 92% of our towers on the front that fall are taken by a level 3
trained onto their cell. Only a level 3 can enter a tower's cell, and a
side can train only on its own cells or next to its active cells
(`RULES.md`), so a tower is breakable by a training only when it stands
next to an enemy active cell.

## The variants

E139, run [47157652463](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47157652463):

| Variant | Change |
| --- | --- |
| control | none (v038 with E133's review nits) |
| prune | the plan found loses the towers that do nothing at the enemy's next turn (above), tried one at a time |
| breakaware | the tower offers of `generate`: a breakable candidate is dropped when an unbreakable one leaves no more cells threatened; a kept breakable tower is also offered with a cover tower beside it; an uncovered breakable tower of ours gets a cover offered when the enemy can pay a level 3 by its next turn |
| both | prune and breakaware |

E139b, run [47164698706](https://github.com/Arthur-Vat/codingame-bots/actions/runs/47164698706),
after the count below showed that breakaware hardly moved the towers built:

| Variant | Change |
| --- | --- |
| control | none |
| breakall | after all the actions of a search step are gathered (the tower offers, step-and-guard, fall-back, the towers on or behind a contested cell, the blockers of the replies), each tower on a breakable cell moves to the neighbour (an empty active cell of ours, not a mine spot, not breakable) that leaves the fewest of our cells threatened after the action, if no more than the tower where it was |
| breakcover | breakall, and when no neighbour does as well, the action is also offered with a second tower on the best such neighbour, when the gold after the action pays for it |

## Screening

800 pairs a variant against `ice-and-fire-v038` on each run's own maps,
4 shards, at CodinGame's speed:

| Run | Variant | Elo over ice-and-fire-v038 [95%] |
| --- | --- | --- |
| E139 | control | −0.9 [−12.0, +10.3] |
| E139 | prune | −8.7 [−20.5, +3.1] |
| E139 | breakaware | −2.2 [−15.7, +11.4] |
| E139 | both | −4.8 [−19.5, +9.9] |
| E139b | control | −11.7 [−23.2, −0.2] |
| E139b | breakall | −0.4 [−14.4, +13.5] |
| E139b | breakcover | −2.2 [−16.6, +12.3] |

The controls have every change off. E137's to E139b's four controls read
+4.3, −8.3, −0.9 and −11.7, and E139b's breakall read −0.4 against a
control at −11.7; neither variant of E139b is distinguishable from v038.
One timeout in breakcover's 1,600 games, none elsewhere.

## How often they fired

Local matches against v038 (30 pairs each; 10 for the offer counts),
counting only the variant's own towers. "Breakable" is a tower next to an
enemy active cell after the ply that built it.

- prune removed 16% of the towers of the plans it was given: 2% at game
  turns 1 to 8, 8% at 9 to 14, 20% at 15 to 20 and 29% later (21% with
  breakaware on as well). The towers that never blocked a training or a
  unit of the enemy fell from 39% of those built to 31%: it removed
  the towers it was meant to. In the screening it read −8.7 against
  the control's −0.9, within the noise.
- breakaware dropped 57% of the breakable tower offers and offered a
  covered pair or a cover on most turns (80% and 82% of the turns with
  tower offers), yet the towers built were breakable as often: 39% at game
  turns 7 to 14 against the control's 40%. The other tower sources offered
  them.
- breakall made the towers built at game turns 7 to 14 breakable in 27% of
  cases (breakcover 22%), for about as many towers a game (9.7 and 10.3
  against 9.8). Against v038 few towers fall within five enemy turns
  (control 8%, breakall 8%, breakcover 11%).

## What was learned

Dropped with E138 (the owner, 2026-12-03). Removing the towers that do
nothing at the enemy's next turn did not gain: prune read −8.7, within the
noise, and E110 and E136, which also built fewer towers, lost. Moving towers
off breakable cells did what the counts show (breakable towers at game
turns 7 to 14 from 40% to 27% and 22%) and gained nothing against v038,
which rarely breaks them (8% of the control's towers gone within five
turns). Where our towers fall most, against zasmu, these matches cannot
measure it.

Two lessons on the code:
- a filter on one source of actions changes little when the search has
  others offering the same kind of move: count what the bot plays, not
  what is offered;
- the first E139b bundle was 105,675 characters, over CodinGame's limit,
  because the minifier left many names unshortened while the new module
  reached the others through a `use` inside a function and `crate::`
  paths; with its imports at the top of the module, the same code bundled
  at 93,800 (v038: 92,454).

The code stays on the branch `claude/ice-and-fire-e139-structural-towers`:
E139's control at commit `20c05ac7` and its variants after it, E139b's
control at commit `23aaa475` and its variants after it. The counts were
made with scratch builds that print what each change did, not committed.
