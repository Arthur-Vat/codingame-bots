# Looking further when it matters: an analysis of dynamic depth

Asked by the owner on 2026-12-13: "could you try to do a theoretical step where you analyze the impacts of the change? I guess there should maybe be a tuning of the search parameters too if we have another search with multiple steps? I liked the idea of dynamic search (i.e. thinking with more steps when necessary - I assume it is really key in the end of the early game / middle game because it is very tactical and we shouldn't over expose). First think of all the aspects to take into account, what could be the various approaches."

Written by Claude from the plan bot's code at `ice-and-fire-v041`, the journal (E018, E027, E063 to E065, E102 to E104, E117 to E120, E122, E125), the loss studies of v037 and v039, and two new measures on v041 (sections 3 and 4; the scripts are not kept, the commands are given). It proposes no change yet: it is the analysis from which the next steps are chosen. Measures of games are observations; a difference between two groups of plies says what goes with what, not what causes it.

**In short:**

- **The search already looks four half-turns ahead (us, them, us, them), but rarely where it matters.** E120's deep step re-ranks the 2 best plans by a whole turn search of ours after each of their 2 worst replies, only in the time today's search leaves. At game turns 13 to 20 that time exists in only about 40% of the turns, against 92% at turns 7 to 9 (section 4).
- **The errors cluster at game turns 13 to 15 in points, but at 7 to 9 in win chances, and losses turn earlier.** In v041's 2,674 games against zasmu (mostly), the large misses and foreseen large removals peak at turns 13 to 15 when a loss is counted in points. Counted in win chances, which depend on the game turn, the misses are most frequent at turns 7 to 9 (section 11). In lost games, the search's own value falls for good at a median game turn 11, mostly gradually and foreseen. Half the losses end on a threat on our HQ that the search has foreseen for two turns or more (section 3).
- **Depth's best target is the removals of turns 12 to 16 that the search did not see coming one to three turns before.** The HQ threats come too late for depth to matter, and the missed cuts need moves in the opponent's model, not depth.
- **The journal narrows the options:**
  - depth gains far more than width (E118 against E117);
  - taking time from today's search in every turn loses (E119);
  - more candidates in free time gain nothing (E120);
  - the opponent model must not get lazier (E103).
- **The most promising approach is dynamic depth:** in the turns a simple trigger marks (game turns 13 to 20, contact), give the deep step a guaranteed share of the turn, and prune it (cutoffs) so that each millisecond counts. The climbs' last quarter changes the plan played by 20 or more in only 4 to 5% of the turns (section 10): that is the time to give the deep step.
- **Much of the turn's work does not reach the choice, and the order can improve (section 10).** About four fifths of the opponent-modelling time binds no contender. The shared memory of 8 replies is filled to 60% with replies to poor plans. In 2 to 6% of the turns, the chosen plan is overrated against replies the turn had already found. Six changes to the order are proposed. The cheapest, a final check against every reply found, costs under 1 ms.
- **The playouts of section 12 were too alike, and sections 12 (M-C) and 13 are corrected by section 14.** From near-even positions, the search's two best plans are near ties in score. In playouts varied enough to be independent games, they differ in win rate by a spread of about 0.15 (0.093 when one plan is the other with a command more or less), and the score's choice between them gains only +0.009 [0.010]. The opponent model misses a worse reply in 4 to 8% of the plies, and the scale of section 11 holds in self-play and against an older release.
- **Whether depth chooses better between close plans is not settled (sections 13 and 14).** Our next turn's search after the 2 or 4 worst replies picks a plan that plays out +0.005 to +0.009 better than today's choice in varied playouts, none clearly (s.e. 0.008), against −0.001 to −0.004 with the earlier near-fixed playouts. The measure depends on how the playouts are played and needs to be rebuilt (section 14) before it can decide between depth and the evaluation.
- **Tune before playing games.** About a dozen knobs interact through the turn's time. The proposal is an offline yardstick: the regret of a configuration's choice as judged by E118's deep teacher, on a bank of positions of game turns 9 to 20, checked first against results the games already gave. Then one experiment, E150, with three variants and an SPRT.

## 1. How v041 thinks a turn

- **The opening** plays until game turn 7 (`HANDOVER_TURN`), with no model of the opponent.
- **From then on, a lethal chain first**, then **hill climbs** (at most 32, `MAX_CLIMBS`) over single actions and macro actions (cuts, blockers). Each plan is scored by the evaluation after the **worst of the opponent's modeled replies**: a memory of at most 8 (`MEMORY_CAP`) built from, for each plan found, its chain to our HQ, its 3 best cuts of up to 5 trainings (`REPLY_CUTS`), bronze's greedy turn, and one climb from its seat of at most 300 tries (`REPLY_EVALS`). The climbs stop at 75% of the way from the soft to the hard limit (`CLIMB_SHARE`); the best plan is then checked against its own replies (E027).
- **The deep step (E120)**, only when the climbs stopped on their own before the time (at the climb cap or out of first actions): the 2 best plans, each after its 2 worst replies, are searched again by a **whole turn search of ours** from the position after the reply, and the plan whose worse leaf scores higher is played. That leaf search models the opponent's reply in its turn too, so where it runs the bot looks **four half-turns ahead: us, them, us, them**. That is the owner's "opponent, then us, then opponent", already there, but for 2 plans, 2 replies, and only in time the climbs leave.
- **Time:** 45 ms of CodinGame's 50 a turn; the deep step stops 4 ms before the turn's end (E122). The leaf searches use the root's caps (32 climbs, 300 tries a reply search) in a few milliseconds each.

## 2. What the journal already says

| Experiment | What it tried | Result | What it tells |
| --- | --- | --- | --- |
| E018 (v007), E065 (v026) | the best plans scored one turn further, our follow-up a fixed answer or a climb against no reply, then the opponent's best cut with its next gold | level | a follow-up that does not defend itself is worth nothing |
| E117 | today's search with 3 or 10 times the time and caps | +17.6, +23.3 | width saturates |
| E118 | the 4 or 8 best plans re-ranked by a whole turn search of ours after each reply, about 1 s a turn | +70.9, +92.9 | **depth is the strongest lever measured**, at 20 times CodinGame's time |
| E119 | the same in 50 ms, today's search cut to 30 to 50% of the turn | −44.5 to +5.4 | taking time from today's search costs more than shallow depth gives back |
| E120 | the deep step in the time left only, 2 × 2 | +5 to +9 in screening; with E116, +29.4 SPRT (v035) | depth pays when it costs today's search nothing |
| E120 variants | 3 × 3, 2 × 3, 3 × 2 with climbs when short | level with 2 × 2 | more candidates or replies in the same free time do not help |
| E122 | budget 43 or 41 ms instead of 45 | −9.4, −9.1 (3,200 pairs) | at the margin, today's search still turns time into strength |
| E098 (its branch only, no journal entry on main), E104 | a stronger opponent climb (several climbs, fuller passes, the best of several) | level, or lower (E098's 4 climbs −28.3) | a better model of the reply alone does not help |
| E103 | a lazier, cheaper opponent model | −73.5 | a weaker model is very costly |
| E063, E064, E102, E125 | a milder or wider reply model at the first ply (a blend with the opponent passing, longer cuts, cuts after moves, walls) | level or lower | changing the first ply's replies does not help |

Two more facts frame any change:
- **The search is noisy.** At a fixed 600 tries, v037 played its own played plan again in only 63 to 70% of the plies (first-contact study). A screening of 1,600 pairs reads about ±8 Elo, and the controls of screenings have ranged from −8.9 to +11.3.
- **Pondering is not allowed** ([docs/CODINGAME.md](../../../../docs/CODINGAME.md)): the time of a turn cannot be spent during the opponent's, and a turn's unused time is lost.

## 3. Where the search is wrong, by game turn (new measure)

`ice-and-fire-review codingame-surprise`, judged by v041's own search at 600 tries, on all of v041's games in the collection: 2,674 games with a judged ply, 42,217 of our plies. Nearly all are test games against zasmu (38,953 plies), 2,487 of them with us as red. We lost 2,135 (80%), so this describes losing to the strongest player more than play in general. Values are in the evaluation's units: an active cell 4, income 3, gold 1, a unit 10 a level; −50 is about 12 cells or 50 gold.

**The kinds of error by game turn** (shares of all our plies in the range):

| Game turns | Plies | Large misses (a reply not modeled, −50 or worse) | Foreseen large removals (10+ cells, expected) | HQ threats not foreseen | HQ threat foreseen and it came |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 to 9 | 5,622 | 1.9% | 0.0% | 0.0% | 0.0% |
| 10 to 12 | 7,984 | 2.6% | 1.5% | 0.3% | 0.4% |
| 13 to 15 | 7,794 | **3.5%** | **4.7%** | 1.3% | 3.9% |
| 16 to 20 | 10,857 | 1.8% | 3.5% | 2.1% | 16.4% |
| 21 to 30 | 8,112 | 1.3% | 2.6% | 1.9% | 28.4% |
| 31 on | 1,848 | 1.4% | 1.0% | 1.8% | 19.7% |

The tactical errors (large misses and foreseen removals) peak at game turns 13 to 15. From turn 16, most plies of lost games are already under a threat on our HQ the search foresees.

**The first decisive event of each lost game**, and what the search expected at our plies before it:

| First event | Losses | Median game turn | Search's value above −50, 1 turn before | 2 turns before | 3 turns before |
| --- | ---: | ---: | ---: | ---: | ---: |
| A threat on our HQ, foreseen, that came | 1,024 (48%) | 19 | 2% | 6% | 10% |
| A threat on our HQ not foreseen | 278 (13%) | 17 | 11% | 18% | 23% |
| A large removal, foreseen | 461 (22%) | 15 | 27% | 37% | 42% |
| A large removal not modeled | 352 (16%) | 14 | 57% | 63% | 68% |
| None | 20 (1%) | | | | |

**Where the search's own value turns for good** (the first of our plies after which it stays at −50 or below to the end):
- in lost games, at a median game turn 11 (quartiles 9 and 15);
- in 356 losses (17%), it is already there at our first searched ply, game turn 7, the end of the opening;
- of the other turning points, two thirds are gradual (the value falls by less than 100 in that turn) and one third sudden;
- only 13% come right after a reply the search did not model;
- in won games, 511 of 539 never turn.

What this says, as observations:
- **The owner's window is right, and a little earlier than the decisive events.** Lost games turn at game turns 9 to 15, mostly gradually and foreseen, and are decided at 14 to 19. The threats on our HQ that end half the losses come when the search has rated the game lost for two turns or more. A deeper look on the turn they come would change nothing.
- **Depth's best target is the foreseen removals of turns 12 to 16** (22% of the losses' first events). In about a third of them, the search saw nothing wrong one to three turns before: a position that turns within two turns is what four half-turns can see.
- **The missed removals** (16%) come from level positions and need a reply the model lacks (moves before trainings in most: 53% of large misses need moves). Depth helps there only by steering away from fragile shapes in general.
- **The gradual slide of turns 9 to 15** is the largest part. Whether depth or the evaluation is missing there is not known: in v037's first-contact losses, the deep teacher changed the move in 47% of the plies but gained a median of 0, with a few large gains (+53 to +243) in 4 of 20 games. That needs measuring (step 0, M4).

## 4. Where the time goes, by game turn (new measure)

A copy of v041 that prints, at each searched turn, whether today's search ended before its time, the time left, whether the deep step changed the move, and which of the plans found was played. It played 140 local games against itself (70 pairs, `--time-scale 0.548`, the session machine's calibration to CodinGame's speed; no fault). Times are given at CodinGame's speed. Self-play, so the positions are v041's own, not zasmu's.

| Game turns | Turns | Today's search ended early (the deep step runs) | Time left then, median | The deep step changed the move | Turns at the time limit: plan played found in the last third of the plans | Climbs, median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 to 9 | 834 | 92% | 21.8 ms | 22% | 37% | 32 |
| 10 to 12 | 839 | 64% | 16.6 ms | 22% | 36% | 32 |
| 13 to 15 | 835 | **38%** | 15.2 ms | 19% | 33% | 25 |
| 16 to 20 | 1,196 | **41%** | 24.6 ms | 18% | 40% | 17 |
| 21 to 30 | 834 | 49% | 31.1 ms | 13% | 44% | 14 |
| 31 on | 297 | 67% | 32.5 ms | 15% | 24% | 17 |

What this says:
- **The deep step runs least where the errors are.** At game turns 13 to 20, today's search uses the whole turn in about 60% of the turns, so E120's depth is absent from most of the turns that section 3 points to. In the quiet turns 7 to 9 it runs in 92%. This is the case for dynamic depth: the time is spent evenly, the need is not.
- **The plan played is often found late, but mostly by small margins.** In turns at the limit, it was found at a median of halfway through the plans, and in the last third in 33 to 44% of the turns. Section 10 measures what stopping earlier would cost: at 75% of the climbs' time, the best plan differs in 12% of the turns but is worse by 20 or more in only 4% (5% at game turns 13 to 20).
- When the deep step runs, it changes the move in 13 to 22% of the turns, less than the 46% E120 measured on v035.

## 5. The aspects to take into account

1. **Which error depth can fix.** The search goes wrong in three ways, and depth helps with one of them:
   - *the reply was not modeled* (large misses: a cut that needs moves, or a training chain wider than the cut finder's): the remedy is the opponent model's width, and changing it at the first ply has always come out level or lower;
   - *the damage was foreseen but no longer avoidable* (foreseen large removals, HQ threats foreseen that came): the position was built a turn or two before. **This is the error depth fixes**, by seeing it at the earlier turn;
   - *a slow slide with no better plan* (11 of the 20 first-contact losses of v037): the evaluation or the strategy, not the search.

   Section 3 measures the share of each, by game turn.
2. **The time.** 45 ms a turn, no pondering, and time unused in one turn is lost. Today's search still turns time into strength at the margin (E122: −9 for 2 to 4 ms less), yet about half of the middle game's turns end early (E120). A deeper step must either use time the search leaves, or take time from turns where the search gains little from it. Section 4 measures both by game turn.
3. **The tree.** Candidates (k), replies per candidate (r), depth in half-turns, and what a leaf is (a whole search, a climb, the evaluation). The cost is k × r leaf searches. Each needs a few milliseconds to mean anything: E119's 3 ms leaves gave nothing. So k × r is about 4 at 50 ms, and **six half-turns are out of reach**. A seventh half-turn for the opponent only is E065, which was level.
4. **Aggregating the leaves.** A plan is worth its worst leaf. With short, noisy leaf searches, the minimum over more leaves is biased down. Compare candidates with the same number of leaves (E120 already skips a candidate with a leaf undone). A switch to another plan could also require a margin δ, as E065 tried.
5. **The leaf searches' own settings.** Today they run with the root's caps (32 climbs; 300 tries a reply search, about 1.3 ms each; a memory of 8), tuned for 36 ms, in 3 to 15 ms. In a short leaf, most of the time goes to the opponent's climb. A leaf may want other settings than the root (fewer climbs, a shorter reply climb), but E103 showed a lazier opponent model costs −73 at the root. At the leaves it is untested.
6. **When to look deeper (the trigger).** Cheap signals:
   - at the start of the turn: the game turn, contact (our cells next to enemy cells), and the opponent's means (its gold and income against the cost of the cuts it could play);
   - after today's search: how far the top plans' scores are apart, how much the worst reply hurts the chosen plan (expected against a pass), and whether the best plan changed in the last climbs.

   One lesson stands: the "setup signal" of the collapse study (the opponent saved gold, built a tower, can afford a wall) fired on 10% of our moves and was followed by a large cut a third of the time. A good trigger must be checked against what it is for: **where looking deeper changes the move for the better**, which a deep teacher can measure offline.
7. **Where the time comes from in a deepened turn.** Five sources:
   - free time only (today);
   - today's search cut in triggered turns only (E119 cut it in every turn, and lost);
   - today's search stopped when its best plan has not changed for some climbs;
   - pruning inside the deep step;
   - exact speedups.
8. **Noise.** At a fixed 600 tries, the search repeats its own move in 63 to 70% of the plies. A deep step that switches plans on noise gains nothing, which argues for a margin, or for leaves long enough to be stable.
9. **Measuring the effect.** The likely gains are +5 to +15 Elo, near a screening's resolution (±8 at 1,600 pairs). Gains against v041 in self-play may not carry to zasmu; a test day against zasmu checks that (ADR 0067). Timeouts matter too: v035 lost 7 of 160 ranking games on time before E122's 4 ms margin, and any new step must stop by that margin.
10. **Code size.** The plan bundle is 77,690 characters of 100,000: room for a modest change.

## 6. The approaches

| | Approach | How | For | Against | Cost |
| --- | --- | --- | --- | --- | --- |
| A | **Cutoffs in the deep step** | Today the second candidate's leaves are all searched, even when its first leaf already scores below the chosen plan's deep score, and its minimum can only go lower. Stop there (an alpha cutoff), and spend the saved time on a third or fourth candidate. | Exact for the decision given the leaf values; makes every millisecond of the deep step count, which C needs | Saves time only when the second candidate is worse, which is often but unmeasured | Small |
| B | **Stop today's search on a plateau** | When the best plan has not changed for K climbs, stop the climbs: the deep step gets the rest | More turns get a deep step | Measured (sections 4 and 10): the plan played is often found late, though mostly by small margins; stopping at 75% of the climbs' time loses 20 or more in 4 to 5% of the turns. A fixed cut is cheap, and a plateau rule is no better | Small |
| C | **Deepen where it matters (dynamic depth proper)** | In turns a trigger marks (game turn, contact, the opponent's means, or today's search's own signals), cap today's search at X% of the turn and give the deep step the rest; elsewhere, as today | Puts depth where section 3 finds the errors, at game turns 13 to 20, where today the deep step runs in only about 40% of the turns (section 4) | E119 lost when the cut applied to every turn; the trigger must be good (lesson 6) | Medium: a trigger, its thresholds, X |
| D | **Quiet and noisy leaves** | At the leaves, search only the noisy ones (the opponent can afford a large cut or a chain to our HQ next turn); value the quiet ones by the evaluation or one climb | Depth is cheaper, so more candidates | E119's climb leaves gave nothing; the noisy leaves are what count, and they are not cheaper | Medium |
| E | **Exact speedups** | Profile v041 again; identical answers on the 2,031 positions; E100 did −38% of the instructions for +32.7 | Helps today's search and the deep step at once; no tuning | The gain is not known before; E117 says more time for today's search alone is worth little | Medium, low risk |
| F | **A static horizon term** | The evaluation counts our HQ under threat only when the opponent can pay its chain next turn (half a win). A graded term for "within two turns" (its gold plus income), or for its affordable large cuts next turn, would warn a turn earlier at every leaf | Cheap; acts in every search | A proxy: the walls (E125) and the front towers (E137) came out level or lower; a term can just as well make the search timid | Small to medium |

Ruled out by earlier results:
- pondering (not allowed);
- more candidates in free time without pruning (E120);
- a lazier opponent model at the root (E103);
- milder or wider first-ply replies (E063, E064, E102, E125);
- follow-ups that do not defend (E018, E065).

## 7. Tuning the parameters

With a deeper step, the knobs that share the turn's time interact. They are:
- today's search: `MAX_CLIMBS` 32, `CLIMB_SHARE` 0.75, `MEMORY_CAP` 8, `REPLY_CUTS` 3, `REPLY_EVALS` 300;
- the deep step: candidates 2, replies 2, `MIN_THINK_US` 1 ms, `LEAN_MARGIN_US` 4 ms, the leaves' soft share 0.6, and a switch margin;
- the leaf searches' own caps, which would be new;
- for C, the trigger's thresholds and the share X.

That is about a dozen knobs. Tuning them by games is out of reach: each setting needs about 1,600 pairs (hours of CI) for ±8 Elo, and the knobs interact.

The proposed method, a yardstick before games:
1. **A bank of positions** from v041's CodinGame games, weighted to game turns 10 to 25 (section 3), a few thousand of them.
2. **A reference:** the deep teacher of E118, about 1 s a turn and +93 Elo over v034, scores the plans.
3. **A configuration's regret** on a position is the reference's value of its own choice minus the reference's value of the configuration's choice. A configuration plays at fixed tries scaled to its time share, so results do not depend on the machine (ADR 0025).
4. **Check the yardstick first** on known results. It must rank E120 on above off, E119's 50% share above its 30%, and 45 ms above 41 ms. If it does not, it is not used. E132 is the warning: weights that predicted outcomes better lost games.
5. Tune a few knobs at a time on the yardstick, then screen the two or three best configurations in games, then run an SPRT.

## 8. Risks

- **Timeouts:** any step near the end of the turn. Keep E122's margin, and check faults in every screening.
- **Self-play bias:** v041 against v041-like bots may not answer like zasmu. The test day against zasmu checks it after an accepted SPRT.
- **The yardstick may not predict games** (E132). This is why it is checked on known results before use.
- **Noise:** a screening's controls have ranged from −8.9 to +11.3. Run a confirmation on a fresh seed before an SPRT for gains under +10.
- **A timid bot:** a static horizon term (F), or a pessimistic minimum over noisy leaves, can make the search give up land it should take.

## 9. Proposed steps

Each step ends at a gate where the owner decides on the numbers.

**Step 0, done here:** sections 3 and 4.

**Step 1, the yardstick (offline, no CI):** a few hours of the session's CPU and a moderate amount of analysis-only code (the bot does not change).
- **The bank:** about 2,000 positions from v041's CodinGame games, mostly game turns 9 to 20.
- **The reference:** the deep teacher (E118's 8 candidates, about 1 s a turn) scores each configuration's chosen plan, giving the regret described in section 7.
- **The configurations measured:**
  - v041 as is;
  - today's search cut to 70, 60 or 50% of the turn, with the deep step guaranteed the rest (2 × 2, and 3 × 2 with cutoffs, approach A);
  - in each, the leaves with the root's caps or with lighter ones.
- **The yardstick is checked first** on what games already decided: E120 on above off, E119's 50% share above its 30%, 45 ms above 41 ms.
- **It answers, by game turn:**
  - Where does depth lower the regret more than the shorter search raises it?
  - Which cheap signal (game turn, contact, the opponent's gold against its cuts, the score gap of the top plans, the damage of the worst reply) tells those turns apart?

**Gate 1.** If some configuration lowers the regret clearly at game turns 13 to 20, and the yardstick passed its check, go to step 2. If not, depth inside 50 ms has nothing more to give, and the remaining lever is speed (approach E) or the evaluation of the slide of turns 9 to 15.

**Step 2, the experiment (E150):** dynamic depth.
- **The trigger:** the simplest that step 1 supports, likely a game-turn window and contact.
- **The share:** X, from step 1.
- **The deep step:** with cutoffs and its candidates.
- **Screening:** three variants against v041 (1,600 pairs each).
- **SPRT:** one for the best variant.
- **Test day:** one against zasmu if accepted (ADR 0067).

**Alongside, if the owner wants:** a profile of v041 and exact speedups (approach E). They help with or without depth.

Not proposed:
- a third turn of ours or a sixth half-turn (no time);
- pondering;
- a plateau rule (a fixed share of the turn for the climbs does as well, section 10);
- the static horizon term (F), unless step 1 shows the search sees nothing two turns ahead even with time.

## 10. How the search spends a turn, and what of it counts (the owner's follow-up)

The owner asked next (2026-12-13): "Could we try to go deeper with the share of 'relevant positions' analyzed? ... the idea is to know if our search or the enemy search is wasted somehow, and how it could potentially be improved. Also what is the current workflow now (us for many positions, then the opponent?) or otherwise? Is there something to improve with the order of the thinking, moreover within the adaptive framework?"

### The order of the thinking today

The two sides are interleaved, and the opponent's replies are shared across our plans:

1. **Our climb 1** builds a plan action by action. It is scored against an empty memory, that is, as if the opponent passed.
2. **The opponent's replies to that plan:**
   - its chain to our HQ;
   - its 3 best cuts;
   - bronze's greedy turn;
   - one climb from its seat: about 60 tries, which stops at its first local best, far below its cap of 300.

   They join a **shared memory** of the 8 replies that left the lowest value on the plan they were found for.
3. **Our climb 2**, and every later one, scores each try as the worst over that memory: about 4 evaluations a try.
4. When a climb teaches nothing new (a plan found before, or no change to the memory), the next climb may not start with the same first action (E014).
5. Steps 2 to 4 repeat until 32 climbs or 75% of the way from the soft to the hard limit. Then comes the **final choice**: each plan is scored against the memory and its own replies, and the best one's replies are checked.
6. **The deep step** runs in the time left (E120).

### An audit of a turn

The same instrumented copy of v041 timed each part of each searched turn. After the move was chosen, and outside the timed search, it recorded which work counted for that choice. It played 80 local games against itself at CodinGame's speed (`--time-scale 0.548`), with 2 s of tolerance so that the after-turn audit could not time it out. The timers cost a little search time: answers took a median 24.6 ms at that scale against 22.7 ms without them. 2,624 searched turns; a turn takes about 40 ms at CodinGame's speed.

**Where the time goes** (shares of the turn):

| Game turns | Our climbs (generating actions) | Opponent's replies: its climb, greedy turn, chain, cuts | Final choice | Deep step |
| --- | ---: | ---: | ---: | ---: |
| 7 to 12 | 39% (3%) | 28%: 21.6, 4.3, 0.1, 0.8 | 4% | 28% |
| 13 to 20 | 47% (15%) | 38%: 27.0, 4.6, 2.9, 2.8 | 3% | 11% |
| 21 on | 42% (20%) | 38%: 25.2, 3.9, 5.1, 2.7 | 2% | 17% |

At game turns 13 to 20, a turn holds about 20 climbs, 770 tries of ours (about 3,100 evaluations, some 4 µs each at CodinGame's speed), 15 reply searches and 960 tries of the opponent's climbs.

**What of it counts.** "Counts" is judged after the turn, by the search's own scoring. A plan is a **contender** when its final score is within 20 of the best. A reply **binds** a plan when it is the one that sets the plan's score (the worst for it).

| Measure | 7 to 12 | 13 to 20 | 21 on |
| --- | ---: | ---: | ---: |
| Our climb time spent on climbs that end as contenders | 42% | 45% | 46% |
| Climbs that find a plan found before | 10% | 10% | 11% |
| Our tries after a climb's last gain (confirming it is a local best) | 34% | 43% | 52% |
| Opponent's tries after its climb's last gain | 17% | 25% | 29% |
| Reply-search time whose replies bind a contender | 22% | 21% | 22% |
| Binding replies that come from the opponent's climb | 96% | 88% | 72% |
| Binding replies found for a plan more than 50 below the best | 24% | 34% | 35% |
| Memory slots holding replies found for plans more than 50 below the best | 62% | 64% | 57% |
| Turns where the chosen plan scores 20 or more lower against every reply found this turn | 3% | 6% | 2% |
| Turns where, against every reply found, another plan beats the chosen one by 20 or more | 1% | 3% | 2% |
| First climb (against no reply) ending more than 50 below the best | 40% | 55% | 44% |
| Climbs stopped at 50% of their time: best plan worse by 20 or more | 4% | 13% | 11% |
| Climbs stopped at 75% of their time: best plan worse by 20 or more | 2% | 5% | 4% |

What this says, with the caution that "counts" is the search's own judgement and that a reply which binds nothing still shapes the climbs through the memory:
- **The opponent's model is nearly all its climb.** The climb gives about 90% of the binding replies and costs a quarter of the turn. The chain and the cuts are cheap and rarely bind before game turn 21. The greedy turn costs 4% and binds 3 to 10%.
- **About four fifths of the opponent's modelling binds no contender.** That is not all waste: replies found for weak plans bind a third of the contenders at game turns 13 to 20. They are the price of a shared memory, and the climbs need them to steer.
- **The memory is kept by the wrong measure.** It keeps the 8 replies that left the lowest value on the plan they were found for. Replies found for poor plans have low values whatever they do, so they fill about 60% of the slots, while replies that hurt the best plans can be pushed out. Hence the 2 to 6% of turns where the chosen plan is overrated by 20 or more against replies the turn had already found, and the 1 to 3% where another plan would have been chosen.
- **About half our climb time ends on plans that are not contenders,** and 34 to 52% of our tries confirm a local best that is already reached. Both are inherent to restarted hill climbing, which explores to find the contenders. A climb that can no longer become one could skip its confirming pass.
- **The first climb is optimistic.** It is scored as if the opponent passed, and ends far below the best in about half the turns.
- **The climbs' last quarter matters in few turns.** At game turns 13 to 20, stopping at 75% of their time leaves a plan 20 or more worse in 5% of the turns. That quarter is what a dynamic-depth turn would give to the deep step.

### Improving the order, within an adaptive turn

Each item is an approach for an experiment, with its expected effect. None is tested.

| | Change | What it fixes (this audit) | Cost | Risk |
| --- | --- | --- | --- | --- |
| O1 | **Final check against every reply found:** score the top plans against all the turn's replies (about 26), not only the memory and their own | Chosen plan overrated by 20 or more in 2 to 6% of the turns, another plan better in 1 to 3% | About 130 evaluations, under 1 ms | Low: it only uses what the turn found; the gain is small (a few Elo at most) |
| O2 | **Memory kept by relevance:** keep the replies that are worst for the current best plans, not those with the lowest value on their own plan | 60% of the slots hold replies of poor plans | Small (re-rank the memory against the top plans after each climb) | Medium: it changes how every climb scores, so the climbs steer differently |
| O3 | **Seed the memory before the first climb** with the replies to passing (the threats already on the board) and last turn's binding replies, where they still apply | The first climb ends more than 50 below the best in about half the turns | Small | Low |
| O4 | **Lazy confirmation:** skip a climb's confirming full pass when its plan is far below the best | 34 to 52% of our tries confirm a local best | Small | Medium: a plan that would have risen is lost; measure how often the full pass finds a gain on such plans |
| O5 | **Reply searches for contenders first:** search the replies of a plan far below the best later, or with a shorter climb | Four fifths of reply time binds no contender | Small | High: replies of poor plans bind a third of the contenders, and a lazier opponent model lost 73 Elo (E103) |
| O6 | **An adaptive split of the turn:** at game turns 13 to 20, climbs and replies until about 75% of the turn, then the deep step on the top candidates with cutoffs, then O1 | The deep step runs in only a third of these turns | Medium | The yardstick decides (section 9) |

In an adaptive turn, O1 and O3 belong in every turn. O2 changes the core and needs its own screening. O6 is the dynamic depth of the steps above. O4 and O5 only free time, so they are worth trying once O6 can use that time.

## 11. Losses measured in win chances, not in points

The owner objected (2026-12-13): "I think losses should not be measured with an absolute threshold. In the early game losing 1 or 2 units may be a big issue." Sections 3 and 10 count a loss as large from a fixed number of evaluation points (50, or 20 between plans). This section puts the points on a scale of win chances that depends on the game turn.

**The scale.** For each game turn, a logistic fit relates the search's value of a position to whether the game was won:
- the data: the 42,217 plies of v041 in section 3's games, of which 92% against zasmu, 17% won;
- the value: clipped to ±1,000, so that the HQ terms (half a win or more) count as decided;
- the check: fitted on half the games and tested on the other half.

| Game turns | Log-odds per 100 points | 20 points, in log-odds | Win chance at the median value | A drop of 50 from the median value, in win chance |
| --- | ---: | ---: | ---: | ---: |
| 7 to 8 | 2.69 | 0.54 | 18% | −12.6 points |
| 9 | 2.51 | 0.50 | 14% | −9.6 |
| 10 | 1.97 | 0.39 | 12% | −7.3 |
| 11 | 1.64 | 0.33 | 11% | −5.8 |
| 12 | 1.37 | 0.27 | 10% | −4.6 |
| 13 | 1.16 | 0.23 | 9% | −3.6 |
| 14 to 15 | 1.27 | 0.25 | 4 to 6% | −1.8 to −2.7 |
| 16 to 20 | 0.84 to 1.07 | 0.17 to 0.21 | 3% | −1.2 to −1.4 |
| 21 to 30 | 0.57 to 0.65 | 0.11 to 0.13 | 4% | −1.1 |

On the held-out games, the fit beats the base rate at every game turn (log loss 0.46 against 0.52 at turns 7 to 8, 0.18 against 0.45 at turns 16 to 17). It is a little pessimistic on the best fifth of the early positions (60% won against 54% predicted at game turn 10).

**What it says.** At game turns 7 to 9, a point of value goes with about three times the change in win chances that it does at game turns 18 to 20. The owner's objection holds: a fixed threshold is too high early and too low late.

**Section 3's misses, measured again.** Each row counts plies whose value after the opponent's turn fell below the search's forecast by the stated amount:

| Game turns | 50 points or more | 5 points of win chance or more | 10 or more | 0.5 log-odds or more | Drops of 50 points worth under 2 points of win chance | Drops of 5 win points that are under 50 points |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 to 9 | 1.9% | 4.4% | 1.8% | 4.0% | 15% | 73% |
| 10 to 12 | 3.0% | 3.4% | 1.6% | 4.4% | 25% | 49% |
| 13 to 15 | 5.5% | 3.2% | 1.7% | 5.2% | 47% | 34% |
| 16 to 20 | 5.1% | 1.9% | 0.9% | 3.9% | 59% | 23% |
| 21 to 30 | 4.5% | 1.4% | 0.6% | 2.7% | 59% | 9% |
| 31 on | 4.1% | 1.4% | 0.5% | 1.8% | 45% | 0% |

- **In win chances, the misses are most frequent at game turns 7 to 9, not 13 to 15.** Three quarters of the early misses that cost 5 points of win chance are smaller than 50 points, so section 3 did not count them. Late, more than half the drops of 50 points happen in games already lost and change the win chance little.
- **In log-odds,** which do not depend on how lost the game already is, the misses are nearly even from game turn 7 to 20 (4 to 5%), and highest at 13 to 15.
- **The two scales answer different questions.** Win chances price a mistake by what it cost the result. That is what Elo counts, but it also says that nothing matters in a lost game. Log-odds price how far the position moved. Neither is the cause of anything: the fit describes how values and results went together in these games, against one main opponent.

**Section 10's audit, measured again.** Threshold 0.25 log-odds: about 10 points at game turns 7 to 9, 20 at 13 to 15, 30 at 18 to 20, 40 at 21 on.

| Game turns | Climbs stopped at 50% of their time: worse plan | At 75% | Chosen plan overrated against every reply found | Another plan better against every reply found |
| --- | ---: | ---: | ---: | ---: |
| 7 to 9 | 9% | 3% | 4% | 2% |
| 10 to 12 | 7% | 3% | 5% | 3% |
| 13 to 15 | 10% | 4% | 8% | 4% |
| 16 to 20 | 13% | 6% | 3% | 2% |
| 21 on | 8% | 2% | 1% | 1% |

Section 10's conclusions hold on this scale. The climbs' last quarter matters in 2 to 6% of the turns. The information dropped by the memory matters most at game turns 13 to 15 (8% and 4%).

**What changes for the plan.**
- **The early middle game (game turns 7 to 12) needs a place in the dynamic-depth trigger.** Before this section, it was set aside as quiet. The deep step already runs there in 64 to 92% of the turns (section 4), so whether more depth would help there is open. That is a question for the yardstick.
- **The yardstick's regret should be in log-odds by game turn** (or in win chances), using this fit, and not in points. The same applies to the 20-point contender margin of any search rule that compares across game turns.
- **The fit should be redone on other opponents and on self-play** before it serves as a yardstick. A finer model is also worth trying, for example by the share of the board and the gold, besides the value.

## 12. Where the errors come from: the opponent model, the scale, and the evaluation against playouts

Every measure above judges the search with its own evaluation. The owner asked (2026-12-13) whether the evaluation and the search's settings should be refitted too. Three measures were made to split the errors between the evaluation, the opponent model and the search.

### M-A. The opponent model, against zasmu's real replies

Section 3's plies (v041's CodinGame games), excluding those with the HQ term, in log-odds of section 11's scale:

| Game turns | Real reply among the modeled | Worse than every modeled reply by 0.25 log-odds or more | By 5 points of win chance or more | Mean miss per ply | Mean amount the real reply was better for us than the worst modeled |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 to 9 | 2.5% | 8.1% | 4.4% | 0.09 | 0.34 |
| 10 to 12 | 2.1% | 7.5% | 3.4% | 0.12 | 0.46 |
| 13 to 15 | 1.7% | 7.7% | 3.3% | 0.19 | 0.74 |
| 16 to 20 | 1.8% | 5.5% | 2.0% | 0.16 | 0.86 |
| 21 to 30 | 2.6% | 3.9% | 1.6% | 0.08 | 0.61 |

- **The model is a worst case, not a forecast.** The real reply is one of the modeled ones in about 2% of the plies. On average, it leaves us 0.3 to 0.9 log-odds better than the worst reply modeled. The plans are judged against a stronger opponent than zasmu usually is. Whether that makes the bot too careful is not measured here.
- **The misses** (a real reply worse than every modeled one) are 8% of the plies up to game turn 15, then fewer. Of those at game turns 7 to 9:
  - 44% remove none of our cells: the loss is in position, not in cells;
  - 69% of those that remove cells need the units' moves;
  - 61% of those that remove cells are cuts that neither cut finder finds.

  From game turn 16 on, the search's own cut finder could find a cut as large in about half of them.

### M-B. The win-chance scale on other games

The same fit as section 11, on the evaluation at the start of each side's turn. Games played locally at CodinGame's speed: 600 games of v041 against itself (one timeout) and 400 of v041 against v030 (v041 +203 Elo). Slopes in log-odds per 100 points, with a 90% interval from resampling games:

| Game turns | CodinGame, v041 against zasmu (mostly) | v041 against itself | v041 against v030 (v041 to act) | v030 against v041 (v030 to act) |
| --- | --- | --- | --- | --- |
| 7 to 8 | 2.69 [2.32, 2.97] | 2.28 [1.83, 2.88] | 2.06 [1.33, 2.90] | 2.67 [1.85, 3.54] |
| 9 | 2.51 [2.26, 2.73] | 3.01 [2.53, 3.45] | 2.19 [1.63, 2.87] | 2.74 [2.17, 3.39] |
| 10 | 1.97 [1.84, 2.16] | 2.55 [2.20, 2.94] | 2.51 [2.01, 2.97] | 2.60 [2.17, 3.16] |
| 11 | 1.64 [1.50, 1.83] | 2.38 [2.04, 2.73] | 2.31 [2.00, 2.76] | 2.54 [2.23, 3.03] |
| 12 | 1.37 [1.24, 1.53] | 2.17 [1.96, 2.49] | 2.21 [1.82, 2.66] | 2.36 [2.04, 2.85] |
| 13 | 1.16 [1.05, 1.29] | 1.93 [1.69, 2.18] | 2.03 [1.71, 2.44] | 2.30 [1.76, 3.05] |
| 14 to 15 | 1.26 to 1.28 | 1.90 to 2.08 | 1.92 to 2.14 | 1.86 to 2.01 |
| 16 to 17 | 1.07 [0.97, 1.20] | 1.54 [1.34, 1.87] | 1.22 [0.89, 1.68] | 1.22 [0.85, 1.96] |
| 18 to 20 | 0.84 [0.74, 0.94] | 1.24 [1.07, 1.50] | 1.09 [0.84, 1.56] | 1.49 [1.18, 1.94] |
| 21 to 25 | 0.65 [0.56, 0.72] | 1.20 [0.99, 1.43] | 1.14 [0.91, 1.80] | 1.25 [0.89, 2.15] |

- **The shape holds in every set:** a point of value counts 2 to 3 times more before game turn 16 than after it.
- **The level depends on the opponent.** Against zasmu, the value predicts the result less from game turn 10 on: the slope is about two thirds of the self-play one. A yardstick played in self-play should use the self-play fit.
- **One difference is open.** Against zasmu, the slope falls from game turn 10. In the arena games, it falls from 16. The evaluation may miss more of what matters against zasmu in the early middle game. These data cannot say why.

### M-C. The evaluation against playouts

*Corrected by section 14: these playouts repeated a few games, which inflated the spread between plans and the conclusions drawn from it.*

The question: when the search ranks two plans, does the plan it prefers lead to better results?

**The positions:** 240 of v041's CodinGame positions at game turns 7 to 30, 30 by band of turns, drawn among those whose value is near even (|log-odds| ≤ 1.2 on section 11's scale). A first draw without that filter was dropped: most of its positions were lost in every playout, and told nothing.

**The plans:** the search (600 tries, no deadline) gave its candidate plans with their final scores. For each position, three distinct plans were kept:
- A, the best;
- B, the second best;
- C, the one whose score is nearest 40 points below the best.

**The playouts:** from each plan, the game was played out 24 to 48 times. Both sides were played by the same search at 400 tries (a random 200 to 600 each turn, which makes the games differ). The result is the plan's win rate. This is a scratch analysis mode (`playout`), not committed. 238 positions gave results, and 204 of them had a plan that won some playouts.

| Game turns | A against B: median gap (log-odds) | A's win rate minus B's [s.e.] | B clearly better | A clearly better | Spread of the true differences | A against C: median gap | A's win rate minus C's [s.e.] | C clearly better | A clearly better |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 to 10 | 0.09 | +0.04 [0.03] | 12% | 12% | 0.23 | 0.97 | +0.19 [0.04] | 5% | 45% |
| 11 to 14 | 0.03 | +0.01 [0.02] | 12% | 7% | 0.16 | 0.53 | +0.09 [0.04] | 9% | 31% |
| 15 to 20 | 0.03 | +0.01 [0.03] | 8% | 12% | 0.19 | 0.45 | +0.02 [0.03] | 10% | 19% |
| 21 to 30 | 0.02 | +0.06 [0.03] | 3% | 14% | 0.21 | 0.25 | +0.12 [0.04] | 9% | 28% |
| All | 0.03 | +0.03 [0.01] | 9% | 11% | 0.20 | 0.49 | +0.11 [0.02] | 8% | 31% |

"Clearly" means two standard errors. The spread of the true differences is the standard deviation of the win-rate difference, less the part the playouts' own noise explains.

Over all pairs, by the score gap:

| Score gap (log-odds) | Pairs | Playout win-rate difference, preferred plan minus the other [s.e.] |
| --- | ---: | ---: |
| below 0.1 | 173 | +0.03 [0.02] |
| 0.1 to 0.3 | 106 | +0.07 [0.03] |
| 0.3 to 0.7 | 129 | +0.04 [0.02] |
| 0.7 or more | 63 | +0.21 [0.04] |

- **The search's best plans are near ties in score but not in results.** The two best differ by a median 0.03 log-odds, yet their playout win rates differ by about 0.2 (standard deviation, noise removed). The preferred one does better by only 0.03 on average, and either one can be clearly better.
- **Below about 0.7 log-odds, the score says little about which plan plays out better** (a rank correlation of 0.18 over all pairs). Above that, it says much (+0.21). In points, 0.7 log-odds is about 28 points at game turns 7 to 10 and 55 to 65 at 15 to 20.
- **The weakest band is game turns 15 to 20.** There, even a plan 0.45 log-odds below the best plays out only 0.02 worse [0.03].
- **What this implies, and its limits:**
  - At the top of the candidate list, the turn's outcome depends on a choice that the evaluation, with today's model of the replies, cannot make. More climbs would not change that: they compare the same scores.
  - What could: a deeper look (the deep step, whose own choice can be checked against these playouts), or a score fitted to playout results rather than game results.
  - The playouts are self-play at 400 tries without the deep step, not games against zasmu. They measure which plan suits this bot's own play, not the best move.

### What changes for the plan

- **The evaluation's judgment between close plans is the main limit measured so far.** The opponent model misses in 4 to 8% of the plies. The climbs' time matters in 2 to 6% of the turns (section 10). Choosing between the two best plans leaves a 0.2 win-rate spread that the scores do not predict.
- **Refitting:**
  - The evaluation's weights should be fitted to pick the better of two sibling plans as playouts judge them, not to predict the game's winner. Plain outcome fits have been tried three times (E017, E132, E134).
  - The playouts give that target directly.
  - The search's settings should be tuned after the structure changes, with the yardstick.
- **The yardstick changes.** A deep-teacher yardstick judges with the same evaluation, so it cannot see this. The first check should be whether the deep step, or E118's teacher, picks the plan that wins more playouts between A and B. If it does, depth is the remedy. If not, the evaluation is.

## 13. Does depth pick the plan that plays out better?

*Corrected by section 14: judged by varied playouts, depth leans positive but not clearly. The conclusion below that depth does not help is withdrawn.*

Section 12 ended on this check. The positions and plans are M-C's: 238 positions; plans A, B and C, each with its playout win rate.

**How each plan was scored with depth.** As E120's deep step scores a leaf:
- the plan's modeled replies (the final memory and its own), the 2 or the 4 worst for us;
- after each reply, our next turn's whole search from that position, at 600 or 3,000 tries;
- the plan's depth score: the worst of those searches' scores.

That is two half-turns more than today's score. It was run as a scratch mode, `depth`, beside `playout`.

| Scorer | Choosing between A and B: win rate gained over A [s.e.] | By game turns 7 to 10, 11 to 14, 15 to 20, 21 to 30 | Choosing among A, B and C | Clearly different pairs it orders right |
| --- | ---: | --- | ---: | ---: |
| Today's score (A by definition) | 0 | 0, 0, 0, 0 | 0 | 72% of 226 |
| Depth: 2 replies, leaves of 600 tries | −0.005 [0.010] | −0.03, +0.02, +0.02, −0.03 | −0.009 [0.013] | 68% |
| Depth: 4 replies, 600 tries | −0.007 [0.011] | −0.03, +0.02, +0.01, −0.02 | −0.001 [0.014] | 71% |
| Depth: 2 replies, 3,000 tries | −0.009 [0.010] | −0.03, +0.02, 0.00, −0.03 | −0.009 [0.013] | 69% |
| Depth: 4 replies, 3,000 tries | −0.009 [0.011] | −0.03, +0.02, −0.01, −0.02 | −0.004 [0.014] | 71% |

- **Depth changes the choice often, but not for the better.** It prefers B to A in 36 to 40% of the positions, yet the plan it picks plays out no better than A (−0.005 to −0.009, each ±0.010).
- **Neither more replies nor stronger leaves help.** In none of the four settings is any game-turn band clearly above zero.
- **The size of the stake.** Between A and B, the playouts' true differences have a standard deviation of 0.20, and B is 0.03 worse on average. A perfect choice between the two would gain about 0.065 of win rate per such position. The depth scores gain nothing of it: the upper end of their 95% intervals is about +0.015, under a quarter of it.
- **Depth carries a little information:**
  - where it agrees with A, A plays out better by 0.043 [0.018];
  - where it prefers B, the two are nearly level (B −0.02 on average, over 96 positions);
  - where it prefers B by 0.25 to 0.75 log-odds, B is better by +0.04 [0.04], within noise.
- **Limits.** The playouts are this bot's own play, without the deep step, from near-even positions drawn at random, not against zasmu. They do not test the turns where a large removal followed. There, depth may still prevent the misses of sections 3 and 12. In these positions, though, it does not solve the choice between close plans.

**What this changes in the plan.**
- **Dynamic depth, as planned, is not the next step.** On this measure, the same evaluation seen two half-turns deeper chooses no better between the plans that matter. E120's variants (2×2 to 3×3 level), E117 (more time) and E119 (depth within 50 ms) pointed the same way.
- **The evaluation's judgment between close plans is the target.** Ways to improve it:
  - fit the evaluation's weights, or a small correction, to choose the better of two sibling plans as the playouts judge them (comparison training), instead of to predict the game's winner;
  - find which terms separate the playout-better plan from the other in the pairs where the playouts disagree with the score, and inspect those pairs.
- **The data cost:** 238 positions took about 25 minutes on four local cores. A fit needs thousands of pairs, so hours locally or a few CI runners.

## 14. Correction: the playouts were too alike

The owner asked (2026-12-13): "Are you sure about the conclusions regarding deeper search? Is the second best plan really different? I don't fully understand the methodology, isn't there a bias?", then whether the win rate is measured correctly. Two checks followed. They found a bias that changes sections 12 (M-C) and 13.

**How the win rate is counted.** A playout is a win when the side that played the plan wins at the end. All 17,136 playouts of section 12 reached a decided end. The win rate does follow what it should:
- by plan A's score: 0.14 below −50, 0.28 from −50 to 0, 0.43 from 0 to 50, 0.61 above 50;
- by the real game: 0.59 from positions of games we went on to win, 0.24 from games we lost.

The "near-even" positions are not even, though: plan A wins 0.31 on average. A third of the plans lost every playout, and those cannot tell plans apart.

**The bias.** The playouts' only randomness was the number of tries each turn (200 to 600), and the search often plays the same plan over that range. A replication with a new seed (plans A and B of every position) showed:
- a plan's win rate correlates 0.96 between the runs;
- 31% of the plans end all 24 playouts the same way;
- only 49% of a plan's playouts are distinct games (by result and length).

The playouts repeated a few games. Section 12's noise correction assumed independent playouts, and section 13 compared choices against those few games. The gap between A and B also replicated (correlation 0.83, a spread of 0.195 from the covariance of the two runs). But it was as large when A and B differ by moves only (0.185), or when one plan is the other with a command more or less (0.206), as when they differ in trainings or buildings (0.196). That fits a game that is sensitive to any small change under near-fixed play, more than a difference in the plans' worth.

**Varied playouts.** The playouts were played again, twice (seeds 11 and 22): on each turn, with a chance of one in two, a side plays a random one of the search's distinct candidates within 15 points of its best, instead of the best.
- 22% of the plans still end all their playouts the same way;
- 56% of the playouts are distinct games.

| Measure | Fixed playouts | Varied playouts |
| --- | ---: | ---: |
| A and B's gap, correlation between two runs | 0.83 | 0.68 |
| True spread of A's win rate minus B's (from the covariance of two runs) | 0.195 [0.161, 0.225] | 0.152 [0.125, 0.175] |
| Spread when A and B differ in trainings or buildings (102 positions) | 0.196 | 0.182 |
| Spread when they differ in moves only (64) | 0.185 | 0.152 |
| Spread when one is the other with commands more or less (72) | 0.206 | 0.093 |
| A's win rate minus B's, mean (the score's own choice) | +0.022 | +0.009 |
| A perfect choice between A and B would gain | 0.067 | 0.056 |

A and B differ by a median of 2 commands. In 43% of the positions they differ in trainings or buildings, in 27% in moves only, and in 30% one is the other with commands added.

**Depth, judged again by the varied playouts** (the same depth scores as section 13):

| Depth scorer | Gain over A, fixed playouts [s.e.] | Gain over A, varied playouts [s.e.] | Varied, by game turns 7 to 10, 11 to 14, 15 to 20, 21 to 30 |
| --- | ---: | ---: | --- |
| 2 replies, leaves of 600 tries | −0.001 [0.010] | +0.009 [0.007] | +0.001, +0.015, +0.023, −0.002 |
| 4 replies, 600 tries | −0.002 [0.011] | +0.007 [0.008] | +0.006, +0.008, +0.005, +0.007 |
| 2 replies, 3,000 tries | −0.003 [0.010] | +0.008 [0.008] | +0.005, +0.019, +0.013, −0.007 |
| 4 replies, 3,000 tries | −0.004 [0.011] | +0.005 [0.008] | +0.007, +0.009, +0.002, +0.003 |

(The fixed column pools the first runs and the replication, so it differs slightly from section 13's table.)

**What is left of sections 12 and 13:**
- **Inconclusive, not negative.** Against varied playouts, all four depth scorers lean positive (+0.005 to +0.009). None is clear, and the 95% intervals reach about +0.025, close to half of a perfect choice (0.056). The result depends on how the playouts are played, so this measure cannot decide whether depth helps. Section 13's "depth does not choose better" is withdrawn.
- **The score's own choice between A and B is also weak** (+0.009 [0.010] under varied playouts). The two best plans are near ties for the evaluation, and nearly so in the playouts too: their true difference is mostly under 0.15 in win rate. Section 12's "a 0.2 spread that the scores do not predict" was inflated by the fixed playouts.
- **What holds:**
  - the opponent model's measures (M-A) and the scale (M-B);
  - likely, the score's preference over plans 0.7 log-odds or more below the best (+0.21 [0.04]). It was measured with the fixed playouts only, but it is large;
  - the audit of section 10.
- **A sound playout yardstick needs:**
  - varied play in every playout;
  - an A/A check (the same plan twice gives no gap) and a check on near-identical plans;
  - positions where both sides still win often;
  - a graded result (the value some turns later, or the land at the end) as well as the win;
  - at least four times the positions to see gains of +0.01;
  - the deep step in the playouts' own play, so that a plan that needs depth afterwards is not undervalued.

## How the measures were made

- **Section 3:** `ice-and-fire-review codingame-surprise --data <the data branch claude/codingame-games at 2fbaaacc6>/ice-and-fire --me Tarleya --judge <ice-and-fire-v041's plan bot built with --features analysis> --release ice-and-fire-v041 --jobs 4 --out <dir>`. The tables come from its `rows.csv`, read by a short script:
  - a large miss is a normal ply with actual − expected ≤ −50;
  - a foreseen large removal is a normal ply whose reply took or cut off 10 or more of our cells with actual − expected > −20;
  - the HQ threat kinds use the evaluation's half-win term (beyond `WIN / 4`);
  - a game's first decisive event is its first ply of one of these kinds or a missed large removal;
  - the turning point is the first ply after which the expected value stays at −50 or below.
- **Section 4:** `ice-and-fire-v041` with one `eprintln!` added after today's search in `think_in` (the game turn, whether it ended early, the time left, the climbs and plans, whether the deep step changed the move, the index of the plan chosen), played with `ice-and-fire-arena match --pairs 10 --seed 1213` then `--pairs 60 --seed 1214`, `--time-scale 0.548 --jobs 2 --show-bot-stderr`. The copy is not kept.
- **Section 10:** the same copy with timers around action generation, each kind of reply search, the final choice and the deep step. Each reply is tagged with its kind and the plan it was found for. After the choice, every plan is scored against the final memory and against all replies found, and the binding reply of each contender is recorded. It was enabled by an environment variable and played `ice-and-fire-arena match --pairs 40 --seed 1215 --time-scale 0.548 --time-tolerance-ms 2000 --jobs 2`, with no fault.
- **Section 11:** a logistic fit per game turn of the result on the value after the opponent's turn (clipped to ±1,000), on section 3's plies, checked on held-out games (games split by the parity of their id). The audit's gaps of section 10 were converted with the same slopes.
- **Section 12:** M-A from section 3's rows. M-B: `ice-and-fire-arena match` of v041 against itself (300 pairs, seed 91501) and against v030 (200 pairs, seed 91502), at `--time-scale 0.548 --time-tolerance-ms 6`, then `ice-and-fire-review bank --all-plies` and the plan bot's `terms` for the evaluation of every position. M-C: a scratch analysis mode `playout` on v041 (a hook records the final candidates and scores; not committed), on 240 positions drawn by game-turn band (seed 1214) from `codingame-judge --bank` of v041's plies, run in four processes (seeds 7 and 99, the second pair from the bank's end; repeated plans merged).
- **Section 13:** a scratch mode `depth` beside `playout`, on the same positions and plans, with leaves of 600 and 3,000 tries, in four processes.
- **Section 14:** the `playout` mode gained a replication of plans A and B (seed 4242), each plan's commands and each playout's result and length, and varied play (`--vary 50/15`: on each turn, with a chance of one in two, a random distinct candidate within 15 points of the best; seeds 11 and 22). The true spread is the covariance of the A-minus-B differences of two independent runs, with a 90% interval from resampling positions.
