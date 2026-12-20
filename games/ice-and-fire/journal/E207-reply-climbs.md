---
id: E207
date: 2026-12-20
pull_request: "#NN"
parent: ice-and-fire-v046
hypothesis: The opponent's model gave the clearest leads around `ice-and-fire-v046` (E202: a larger memory of its replies, longer reply climbs); a second climb of the opponent's in each reply search, barred from the first one's first action, finds replies of another kind for the memory and beats `ice-and-fire-v046`, at the same tries or more.
change: "`REPLY_CLIMBS` (1 before E207, off by default): 2 climbs of 300 tries, 2 of 200, or 3 of 200."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

Each reply search adds to the memory the opponent's lethal chain, its best
cuts, a greedy turn and one climb of its own (E019). In E202, a memory of
10 replies beat one of 6 by +15.2 Elo and reply climbs of 400 tries beat
200 by +7.6: what the search knows of the opponent's answers weighs more
than more climbs of ours (64 against 48 climbs: −2.7). A second climb,
barred from the first one's first action as our own climbs are (E014),
finds the opponent's next-best plan, a reply of another shape than the
best one.

## Change

`search.rs`: after the opponent's climb, `replies` runs `REPLY_CLIMBS − 1`
more, each with its own `REPLY_EVALS` tries and barred from the first
actions of the climbs before. At 1 (the default) the answers on the 40
positions of the time bank are those of v046. At 2, 27 of the 40 answers
change and the search takes 13.0% more instructions (2,717.3 M against
2,404.8 M).

## Screening

Pending.
