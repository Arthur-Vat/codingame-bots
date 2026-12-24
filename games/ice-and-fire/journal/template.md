---
id: ENNN
date: YYYY-MM-DD
pull_request: "#NN"
parent: the release (or baseline bot) the candidate is tested against
hypothesis: One sentence on what should get stronger, and why.
short: the hypothesis in a few words, for the journal index
change: One sentence on what the code does differently.
release: the candidate's file name without .rs, or none once dropped
sprt: pending | accepted | rejected | inconclusive | smoke test failed | not run
elo: the SPRT's Elo estimate with its 95% interval
pairs: pairs played by the SPRT
full_time: the Elo with its 95% interval at CodinGame's limits: the SPRT's own since ADR 0042 for this game, the confirmation's before
screening: what the screenings and any earlier run said, or why no SPRT was run, else none
decision: pending | waiting | promoted | dropped, then a note if any
cg_rank: rank and league on CodinGame if read after a submission or reported by the owner, else not reported (none for a dropped experiment)
---

What was tried, what the results say, and anything worth remembering.
Copy the SPRT comment's summary here.

Quote a header value that holds `: ` or ` #`. An experiment that ships in another's
release has `shipped_with: ENNN` in place of `release` and `decision`, never copies
that release's result, and, without an SPRT of its own, has `sprt: not run` and
`none` for `elo` and `pairs` (ADR 0072). Then run `scripts/results-tables.sh --write`.
