---
id: E199
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v045
hypothesis: The leads of E196 (cut threat of the side to act), E197 (more climbs) and E198 (longer cuts at the root and in the replies) add up, and so may a threats term that counts the side not to act less, as E196's term gained by doing; together they beat `ice-and-fire-v045` by more than any alone.
change: One branch with E196's, E197's and E198's switches, and `THREAT_IDLE_PCT`, the share of the threats term (E023) counted for the side not to act (100 in v045); E196's term also skips the search of a side whose share is 0.
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

The owner (2026-12-19) asked to iterate and stack on the campaign's three
directions (unpunishable incursions, level-2 units and missed cuts,
speed-ups that need not be exact) until an SPRT shows +40 Elo. E196, E197
and E198 each led by about +10 in screening; none alone is near +40.

E196's term gained only once the side not to act no longer counted (its cut
waits a turn while the side to act can meet it). The threats term (E023,
E037) counts both sides alike: the cells the side to act can take now, and
the cells the other side could take after the side to act has played.
`THREAT_IDLE_PCT` counts the latter at a share.

With every switch at v045's value the branch plays as v045: same answers on
the 40 positions of the speed bank at 600 tries (callgrind, 2,283.7 million
instructions).
