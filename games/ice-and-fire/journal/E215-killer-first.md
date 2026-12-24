---
id: E215
date: 2026-12-20
pull_request: "#499"
parent: ice-and-fire-v046
hypothesis: "Rating each plan first against the remembered reply that refuted the plan rated before it passes the same plans in fewer evaluations; v046's turns are bound by the time, so the evaluations saved buy more climbs and beat `ice-and-fire-v045` by more than v046 does."
short: "Rating each plan first against the reply that refuted the plan before passes the same plans in fewer evaluations (7.0% fewer instructions) and, with turns bound by the time, beats `ice-and-fire-v045` by more than v046"
change: "`KILLER_FIRST`: a plan's rating tries first the memory's reply that last brought a plan's score to or below the bound, then the others in the memory's order (off before E215)."
release: ice-and-fire-v046
shipped_with: E199
sprt: accepted
elo: +52.5 [+28.2, +77.3]
pairs: 320
full_time: +52.5 [+28.2, +77.3]
screening: "kf +37.7 against E213's control +36.4 on the same maps (1,600 pairs), +38.2 against +35.1 on other maps (E216)"
decision: promoted (#499)
cg_rank: none
---
## Why

On 40 banked positions at 600 tries, v046 rated 22,924 plans against its
memory of replies: 11.1 replies on average, of which 5.6 were evaluated.
Two thirds of the plans were refuted (a reply brought them to or below the
best score so far), after 3.1 replies on average; the others needed all
of them. Plans next to each other in a climb differ by one action, so the
reply that refuted one likely refutes the next. Local games of v046
against v045 show its turns bound by the time: only 9% of them stop at the cap
of 56 climbs (4 pairs, 198 turns).

The order leaves every accepted plan's score unchanged and every refused
plan refused; only the score reported for a refused plan, which the
climbs' hints use to order actions, can change. On the 40 positions the
switch takes 7.0% fewer instructions (2,980 million rather than 3,205) and
6 of the 40 answers differ.

## Screening

On GitHub (`screen.yml`), against `ice-and-fire-v045`, on E213's maps
(seed 2130), 1,600 pairs; then in E216 with E213's lead.

| Run | Variant | Change | Pairs | Elo [95%] |
|---|---|---|---:|---|
| 50578161683 | kf | `KILLER_FIRST` | 1,600 | +37.7 [+27.3, +48.2] |

No faults. +1.3 over E213's control (+36.4) on the same maps, about what
E156's value of time (some 5 Elo for every 10% of speed, once the caps
grow with it) gives 7% of speed when the caps do not bind; within the
noise of E213's second control.

In E216, on new maps (seed 2180, run 50582372760): kf +38.2 [+27.7, +48.7]
against the control's +35.1 [+24.6, +45.6], 1,600 pairs each; with km25
it led km25 alone by +5.0 and +9.2. The switch is on in
`ice-and-fire-v046`.

## SPRT

In `ice-and-fire-v046`, accepted on #499 at `932395b` against
`ice-and-fire-v045` after 320 pairs, +52.5 [+28.2, +77.3] (E199).
