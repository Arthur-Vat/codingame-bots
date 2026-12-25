---
id: E224
date: 2026-12-25
pull_request: none
parent: ice-and-fire-v052
hypothesis: "Networks that also learn the positions the search asks about, and how those of one search compare, with the search's settings tuned again around them, beat `ice-and-fire-v052`."
short: "Networks that learn what the search asks, and settings tuned again around them, beat `ice-and-fire-v052`"
change: "In progress."
release: none
sprt: none
elo: none
pairs: none
full_time: none
screening: none
decision: pending
cg_rank: not reported
---

E223 ended with a bot limited by how it judges turns: ten times the time brings it 30 Elo, and a far wider search rarely finds a better turn. So this entry works on what the networks learn first, then on the settings of the search.

Errors are those of E223: on pairs of plans of one turn, sets n0 and n40, lower is better. The large network of v052, q53: 0.4501, 0.4511.

## The networks learn what the search asks

So far a network learns the positions that games go through. The search asks it something else: what a turn is worth after each of hundreds of plans, most of which no game follows, and only how those compare matters. Two changes, each with a flag:

- `playouts --leaves 1` of the bot writes, for each search of its games, 16 of the positions it asked the score of. They have no result: only networks already trained say what they are worth.
- `fit --leaves SHARE --apart WEIGHT` makes that share of a step's positions such leaves, and adds the loss of how the 16 of a search compare, without what they are all off by.

## Twice the parts in the cells' weights

A network's weights for each bitboard and cell are sums of 8 products. With 16 (run 51820523301; 256 units, taught, 27,500 steps): 0.4547, 0.4541, against 0.4555, 0.4555 with 8. A gain about as small as what the seed changes, for twice the characters: dropped.

## Networks taught by the large ones do not pass them

Batch 17 of E223 (run 51817108706): taught by q52, q53, tf6 and wb1 with a share of the results, 55,000 steps, half of a full training.

| Network | n0 | n40 |
|---|---|---|
| 512 units, the games of q52 | 0.4517 | 0.4513 |
| 512 units, half of these games (E223's correction) | 0.4510 | 0.4517 |
| the mean of these two | 0.4505 | 0.4507 |
| 256 units | 0.4522 | 0.4529 |
| *q52, a teacher, trained in full on results alone* | *0.4501* | *0.4500* |

Teaching saves time, not error: these stop just short of their teachers. Half of the games does as well as all of them, and the networks stay 12 points off what their teachers say: what they lack is the means to represent it, not games.
