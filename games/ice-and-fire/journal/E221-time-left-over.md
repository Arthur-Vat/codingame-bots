---
id: E221
date: 2026-12-24
pull_request: "none yet"
parent: ice-and-fire-v049
hypothesis: "`ice-and-fire-v049` leaves much of its turn unused, most of all at turns 4 to 7, just before its games against the best players are decided: spending that time on more plans, or on deeper checks of the best ones, beats it."
short: "The time `ice-and-fire-v049` leaves unused, spent on more plans or deeper checks, beats it"
change: "The deep step chooses among plans whose replies were searched; the rest is to be chosen from the measures below."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
screening: none
decision: pending
cg_rank: not reported
---

## Why

**Time is left over.** Of the 45 ms the bot allows itself, v049's main search
ends after about 5 at turns 4 to 7, and after 21 to 25 later. The rest goes to
the deep step, which compares 3 plans on their 2 worst replies each. It changes
the move in 28 to 49% of turns, so what it is given to compare matters.

**That is where the games are lost.** In v049's ranking games on CodinGame
(submission 42094365), the 50 against zasmu and Yizhi1026, means of ours /
theirs once both sides have played the turn:

| Turn | 26 won: cells | 24 lost: cells |
|---|---|---|
| 6 | 16 / 16 | 16 / 16 |
| 9 | 30 / 28 | 28 / 30 |
| 12 | 39 / 33 | 34 / 39 |
| 15 | 47 / 34 | 34 / 47 |

Level at turn 6, apart from turn 9 on. The table shows when the games part, not
why: it sorts them by their result.

How the 35 lost games were settled (`codingame-moments`): 16 by a cut of many
cells (median turn 16.5), 13 by a chain of trainings that reaches our HQ (median
turn 23, paid from 152 gold saved, against 8 of ours), 2 by debt, 4 by no single
moment. 3 of the 35 were lost by our own timeouts.

**Its score sees the result late.** In the same 50 games, how often the
search's score of a won game is above that of a lost one: 70% at turn 7 (17 won
and 17 lost games compared), 75% at 8, 85% at 9, 92% at 12. Replies it did not
foresee do not explain the losses: 21% of the games with a large miss were lost,
23% of those without (`codingame-surprise`, 160 games).

**Looking further has paid before.** In December, on v042, whole searches 2 to 3
turns ahead at turns 7 to 10 gained much when their time was not bounded (+92
and +162 over 200 pairs against itself). Cheap rollouts did not.

## The flaw of v049, fixed first

The deep step could choose a plan whose replies the search had skipped (E220,
"A flaw left in"). It now considers only plans whose replies were searched.

## What is measured

Run 51608524136: games at real time, not at a set number of tries as in E220,
since the question is what to do with time. Both sides draw at random, among
others:

- more plans once the main search has run out of first moves: the 6 best, each
  less one command (or two in a row), climbed on from there;
- the chosen plan tested against harder replies, up to 4 times, the choice made
  again after each;
- the deep step's candidates (2 to 12), replies (1 to 5), and the time given to
  each of its searches;
- when the main search must stop;
- a share, 0 to 200%, for each term of the hand-made evaluation;
- four networks;
- a turn 0.7 and 1.4 times as long, to know what time itself is worth.

Run 51619396748, the same kind of games: whole turns played out by both sides
after each leaf of the deep step (0, 1 or 2 of them, in all turns or up to turn
10), and four newer networks.
