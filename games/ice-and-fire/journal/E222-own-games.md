---
id: E222
date: 2026-12-24
pull_request: "none yet"
parent: ice-and-fire-v050
hypothesis: "A network fitted on `ice-and-fire-v050`'s own games, alone or averaged with another, and a larger share of the hand-made evaluation beside it, beat `ice-and-fire-v050`."
short: "A network fitted on `ice-and-fire-v050`'s own games, and a larger share of the hand-made evaluation, beat it"
change: "To be chosen from the measures below."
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

**The newest games gave the best network** in E221: fitted on v049's own playouts
alone, it gained 32 Elo over the one before. v050 is stronger and searches from
turn 1, so its games hold positions no network has learned from.

**A second opinion.** Adding the hand-made evaluation to the network's score makes
it predict results a little worse, yet wins games (E221: 40% is worth 16 Elo over
25%). A guess at why: the search plays the plan its evaluation overrates most, and
an independent evaluation corrects some of that. If so, the mean of two networks
should gain in games more than it does in prediction. A network takes about 12,300
characters, and v050 leaves 17,247.

## What is measured

- **Eight networks** on v050's own playouts (run 51674156736; trainings
  51684541850): from scratch, from an earlier network, wider, with more inputs,
  and with v049's games added.
- **Round 6** (run 51684584340), at the real limits, both sides drawing at random:
  one network, or the mean of two or three; 40, 90 or 140% of the hand-made
  evaluation; near ties within 7 or 13 points; 6 or 4 deep candidates.

## Left by E221's review

To try here, since each changes the bot: the deep step checks the clock before it
rates the candidates' replies, not after; the network's cache holds a place for
each of the 20 replies remembered. The rule that only plans whose replies were
searched reach the deep step needs a test.
