---
id: E205
date: 2026-12-19
pull_request: "#NN"
parent: ice-and-fire-v046
hypothesis: E202's two clear leads hold alone and together: a larger memory of the opponent's replies (`MEMORY_CAP`) and more tries for the opponent's reply climbs (`REPLY_EVALS`) beat `ice-and-fire-v046`, and E204's lead (the threats of movers we can take first counted at half) and the replies' longer cuts add to them.
change: "`MEMORY_CAP` 10, 12 or 14 (8 in v046), `REPLY_EVALS` 400 (300), and with both at 12 and 400, `KILLABLE_MOVER_PCT` 50 (E204) or `REPLY_CUT_EXTRA` 2 (E201)."
release: none
sprt: pending
elo: none
pairs: none
full_time: none
decision: pending
cg_rank: none
---
## Why

In E202's design around `ice-and-fire-v046` (15 constants, 32 runs of 400
pairs), two main effects stood clear of the noise: a memory of 10 replies
rather than 6, +15.2 Elo (z 4.2), and reply climbs of 400 tries rather than
200, +7.6 (z 2.1). E201 had a memory of 10 at +9.8 on its own. A larger
memory scores each plan against more of the opponent's replies found for
the other plans, so the plan played is checked against more of what the
opponent may do; it costs a little more a plan. Larger memories than 10
were never screened.

## Screening

Pending.
