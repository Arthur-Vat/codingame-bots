# A Code of Ice and Fire: what this game and related games teach

A focused scan made on 2026-12-10, CodinGame first, then beyond it, for the plan in phases of the project audit (research step, before the big bets are fixed). It answers one question: what do the strong bots of this game, and of CodinGame games that share its traits, do that we do not, and what does that say about the three bets: A, an evaluation learned from a deeper search; B, a faster core; C, a macro-decision layer above the turn search. The first scan of this game's sources is [README.md](README.md); generic methods for turns of many commands are in [docs/research/multi-action-turns.md](../../../docs/research/multi-action-turns.md). Neither is repeated here.

Every claim names its source. The forum threads were read in full as raw text (`https://forum.codingame.com/raw/<topic>`), and a post is cited by its number in the thread. Other games are evidence of what *can* work in a game with similar traits, not of what works here: each idea below names the traits it depends on, and the verdicts weigh this game's own sources first.

## The traits that pick a method

| Trait | A Code of Ice and Fire | Source |
| --- | --- | --- |
| Players | Two | [RULES.md](../RULES.md) |
| Turn order | Alternating: red plays a whole turn, then blue | [RULES.md](../RULES.md), line "Players alternate" |
| Information | Perfect, deterministic | [RULES.md](../RULES.md) |
| Commands per turn | Many: moves, trainings, towers, mines, in any order | [RULES.md](../RULES.md) |
| Coupling of units | Strong: a cut removes every unit and cell it disconnects; units "can't be planned independently" | teccles, [2019 #25][ice-25] |
| Economy | Gold and upkeep tied to the active territory | [RULES.md](../RULES.md) |
| Time | 1,000 ms for the first answer, 50 ms after | [RULES.md](../RULES.md), "Constraints" |
| Code size | 100,000 characters: complex logic fits once minified, a large network does not (about 38,500 characters free today) | [CLAUDE.md](../../../CLAUDE.md), the audit |

Two of these set Ice and Fire apart from the related games below: its turns alternate, where Fall Challenge 2022's and Winter Challenge 2024's are simultaneous (arturgo, [F22 #13][f22-13]; reCurse, [W24 gist][w24-1]); and one move can swing the game ("a large swing of momentum that is very hard to recover from", reCurse, [2019 #30][ice-30]).

## This game's own sources, rechecked

The 2019 thread ([topic 105722][ice]) and the 2020 debrief ([topic 186956][wt]) were reread for four questions the first scan did not answer: time use, macro decisions, the opponent's reply and how evaluations were tuned.

**Time.** The top bots did not need the 50 ms. Neumann (12th): "The whole AI used rarely more than 2ms" ([#10][ice-10]). kovi (10th): "performance optimization was not crucial" ([#33][ice-33]). reCurse (1st): "optimization was not the absolute end-all be-all", and "3 of the top 4 bots were coded in garbage collected languages" ([#30][ice-30]). ValGrowth (6th) gave 10 ms to moves and the rest to trainings and buildings, by simulated annealing ([#34][ice-34]). The one use of the long first turn reported is MSmits's (17th): a beam search over the first 12 turns, width 5,000 ([#21][ice-21]). Speed mattered for testing: reCurse self-played "a little under 1000 games per minute" ([#30][ice-30]).

**Macro decisions.** Most top bots decide to save gold above the level of single actions:
- reCurse doubled the weight of gold and income "past an arbitrary turn number", which "stopped overspending and overdefending in the mid game, instead building up income and gold reserves to prepare attacking" ([#30][ice-30]).
- ValGrowth: early, "securing a lot of areas is the most important task"; later, "saving gold is more important than securing areas" ([#34][ice-34]).
- eulerscheZahl (4th) stops his turn after the attacks to save gold when the opponent's gold exceeds its income plus 20, or when he can afford a lethal wave first ([#5][ice-5]).
- k4ng0u (25th), when the game can be finished next turn, skips the cuts, towers, trainings and mines that follow ("save money!", [#41][ice-41]).
- NinjaDoggy (3rd) plays each turn twice, once with 15 gold held back, against overspending into a cut ([#45][ice-45]).
- Nerchio, first of the 2020 event's progression ranking: "At some point in the game it is a very good idea to start banking money", around turn 8 ([2020 #2][wt-2]).

None of these is state-aware beyond a few thresholds: the switch is a turn number, a gold comparison or a second pass. No post describes a search over macro plans.

**The opponent's reply.** reCurse's memory of opponent replies, kept as a minimum over them, gave "a massive improvement in strength" ([#30][ice-30]); our plan bot is built on it ([bots.md](../guides/bots.md), the `plan` row). Other top bots checked one reply: NinjaDoggy runs the opponent's cuts and a greedy move inside his evaluation ([#45][ice-45]); eulerscheZahl, after each cut of his, looks for the opponent's counter and blocks if it is worth more ([#5][ice-5]); teccles plays out lines of "our cuts, then their best cuts" and scores each line ([#25][ice-25]).

**Tuning.** No top post describes tuning weights automatically. teccles: "Play with some magic numbers. I never changed the values of these" ([#25][ice-25]). reCurse kept the evaluation for last, "a lot easier to tweak towards the end" ([#30][ice-30]). The only learned bot is PED's (27th): a network of 8,981 weights trained to imitate the actions of the top five from 71,000 replays; "Because of the 100k characters limit" it had about 300 inputs ([#42][ice-42]).

**The 2020 debrief** ([#2][wt-2]) adds no new method. It names what a strong bot needs: direct kills, the opponent's next-turn kills, cuts of any shape, defence against cuts, a separate value for level-3 units, fast expansion, and banking gold.

## Related games, chosen by traits

Chosen for many commands per turn, two players, a territory or economy at stake, and a 50 ms turn. Each thread was read in full; the table lists the methods of the players ranked highest who wrote one.

| Game | Traits shared with Ice and Fire | Traits not shared | Top methods (rank, author, source) |
| --- | --- | --- | --- |
| Fall Challenge 2022, "Keep Off The Grass" | Grid, territory, many units, perfect information | Simultaneous moves | 1st delineate: rules and noisy BFS, a fitted model of money against squares ([write-up][f22-1]). 3rd Saelyos: a genetic algorithm alternating between two populations, one per player, at depth 1 ([#14][f22-14]). 4th ValGrowth: hill climbing where "two players alternatively improve their moves", after reCurse's Ice and Fire post ([#45][f22-45]). 8th eulerscheZahl: hill climbing on unit targets ([#2][f22-2]). 10th MSz: hill climbing and the Hungarian method, the opponent's actions computed ([#41][f22-41]). 15th arturgo: an approximate Nash equilibrium by multiplicative weights ([#13][f22-13]). 30th jacek: a network evolved by evolution strategies, 25,000 generations ([#4][f22-4]) |
| Winter Challenge 2024, "Cellularena" | Grid, territory, many organisms, resources and income, captures that remove a subtree | Simultaneous moves | 1st reCurse: a small network (policy and value) trained by self-play reinforcement learning, alpha-beta over 4 candidate turns per player, depth 2 to 3 ([gist][w24-1], read through an agent's fetch; [#81][w24-81]). 3rd aCat: beam search and greedy, a hand-written linear evaluation, max depth 7 ([#95][w24-95]). 5th delineate: a greedy plan of depth 1 to 4 with about 20 hand-tuned factors and parameter sweeps ([#74][w24-74]). 7th blasterpoard: a deep beam on the first turn, then a two-population genetic algorithm at depth 1 ([#66][w24-66]). 13th frictionless: greedy paths scored by gain per turn ([#80][w24-80]). 14th miklla: the top N moves of each side solved as a matrix game by CFR+ ([#76][w24-76]) |
| Ghost in the Cell | Economy (production), many orders per turn | Graph of factories, hidden bomb targets | 1st Agade: heuristics; whether to increase production decided by a 20-turn self-play rollout ([post-mortem][gitc-1]) |
| Code Royale | Economy, buildings | Continuous map, few units of ours, hidden information | 4th IloIlo: a genetic algorithm at depth 10 ([#16][cr-16]). 5th MSmits: heuristics with simulation for evasion ([#23][cr-23]). 10th eulerscheZahl: "For the macro game (where to build, what to build) I use heuristics. But for the micro game (how to escape from knights) I have a simulation" ([#12][cr-12]) |
| Spring Challenge 2026, "Troll Farm" | Economy, several units, long plans | Mostly a race for resources, little fighting (per the posts read) | 6th wala: a role per unit and a priority order, simulated until the roles are done, then scored ([#31][tf-31]). 8th laconic_pixel: three strategy profiles chosen from the map, a mission planner ([#23][tf-23]). 14th xSkyline: abstract actions per unit, the top 5 of each combined ([#11][tf-11]). 23rd eulerscheZahl: random macro actions simulated 15 turns ahead ([#26][tf-26]). The 1st place's write-up (delineate, [#15][tf-15]) is a gist this session could not open |

What these games show:
- **Depth-1 search over whole turns, with a hand-written evaluation, reaches the top 5** in every grid game above, as in Ice and Fire 2019. The variants differ in how they explore the turn (hill climbing, genetic algorithm, beam), not in depth.
- **Optimising both sides' turns in alternation** (Saelyos, ValGrowth, blasterpoard) is the related games' form of reCurse's memory of replies. ValGrowth tried both: "in A Code of Ice and Fire, it was better to take the minimum for all opponent actions, but in this game it was better to take average. I assume this is because this game is simultaneous" ([F22 #45][f22-45]). Our alternating game keeps the minimum.
- **A learned evaluation won one of these games** (reCurse, Winter 2024), with self-play reinforcement learning on a small network and a shallow search, within the size limit. Its author adds that the search on top gives "around +4 points vs just using max-policy" in his local league ([#81][w24-81]). The other learned bots ranked 27th (PED, Ice and Fire) and 30th (jacek, Fall 2022).
- **The macro choice that mattered most is a trade-off between economy and position**, decided by a model or a rollout rather than a fixed turn: delineate's money against squares, fitted on toy maps ("I found big arena performance differences from small tweaks to this part", [write-up][f22-1]); Agade's "to increase or not", answered by self-play ([post-mortem][gitc-1]); MSz's units-against-terrain trade-off, which he tuned per map size and judged "not enough" next to delineate's model ([F22 #41][f22-41]).

## Research articles

Seen through search summaries only, not read; listed as leads for the bet that needs them.
- Search bootstrapping (an evaluation trained toward the value of a deeper search, after Veness et al.), summarised in [Learning position evaluation functions used in Monte Carlo softmax search][a-boot]: the closest method to bet A.
- A Go study of distilled networks ([Research Square, preprint][a-distil]): small ranking errors of a distilled network piled up under search, and a pairwise ranking loss on sibling positions helped. Our hill climbing compares sibling turns, so a ranking objective fits it.
- Hierarchical expansion for combinatorial actions ([Roelofs's thesis][a-he]), Elastic MCTS with state and action abstraction ([Dockhorn and Perez-Liebana][a-elastic]), and a planner whose abstract tasks guide MCTS ([Neufeld's dissertation][a-neufeld]): leads for bet C.

## Ideas that could transfer

| Idea | Source | Traits it depends on | Bet |
| --- | --- | --- | --- |
| Decide a macro option by rollout: commit to it, self-play some turns with a cheap policy, judge the end | Agade, [GitC][gitc-1] | Deterministic, a cheap policy to roll out | C |
| Fit one key trade-off (gold kept against territory and threats) on controlled positions, rather than a fixed weight or schedule | delineate, [F22][f22-1]; MSz, [F22 #41][f22-41] | Economy tied to territory | C, A |
| State-aware saving rather than a turn number: we tried gold weights by turn and lost (E113, E115, E007 below) | Our journal | Banking gold for one decisive chain ([2020 #2][wt-2]) | C |
| Learn the evaluation, then keep a shallow search on top; train it with a ranking loss between sibling turns | reCurse, [W24][w24-1]; [Go study][a-distil] | A small network within 38,500 characters | A |
| Use a learned policy to order or prune candidate actions | reCurse, [W24][w24-1] | Same | A |
| Spend the 1,000 ms first turn on a long plan | MSmits, [2019 #21][ice-21]; blasterpoard, [W24 #66][w24-66]; reCurse, [W24][w24-1] | Our opening already plans 9 turns in about 610 ms ([bots.md](../guides/bots.md)) | — |
| Sparring partners with fixed styles (economy only, aggressive, older versions) to catch regressions outside the targeted behaviour | laconic_pixel, [TF #23][tf-23]; Agade checking older versions, [GitC][gitc-1] | None | Evaluation |
| Count the cells the opponent can take next turn as lost in the evaluation | frictionless, [W24 #80][w24-80]; ValGrowth, [2019 #34][ice-34] | — | Already in our bot ([E023](../journal/E023-safe-territory.md)) |

Not transferable: the matrix-game and Nash methods (arturgo, miklla) and averaging over replies (ValGrowth in Fall 2022) answer simultaneous moves; Ice and Fire's turns alternate.

## Beyond CodinGame

Searched on 2026-12-10 for competitions and research outside CodinGame: Kaggle's Lux AI and Halite, Generals.io, the microRTS competition, research platforms for turn-based strategy games, and work on small evaluations trained from search. The papers and pages named were read; the rest is marked.

**Learned agents now beat hand-built bots in grid strategy games, at a size we cannot ship.**
- Generals.io (a grid, territory, armies, one general to protect; one move per turn and fog of war, unlike Ice and Fire): an agent trained by imitation then self-play reached the top 0.003% of the 1v1 ladder after 36 hours on one H100 GPU ([Straka and Schmid 2025][g-agi]). A second agent, a transformer trained by self-play alone on the win/loss reward, ranked first in all ten weekly standings of a two-month deployment, with "seven days on four GPUs" ([Straka and Schmid 2026][g-super]); the deployed network has 15.4 million parameters ([the author's blog][g-blog]).
- microRTS (a real-time strategy game with many units and 100 ms a step, no GPU at play time): RAISocketAI was "the first DRL agent to win the IEEE microRTS competition" (2023), after "Scripted agents have predominantly won the five previous iterations"; it trained for 70 GPU-days, and fine-tuning per map was "critical" ([Goodfriend 2024][mrts]). A secondary source says a scripted bot, TMA, won again in 2024 (search summary, not checked).
- The hand-built bot the Generals.io agents overtook, Human.exe, was "a strict priority cascade of roughly thirty precomputed plans, a belief model [...] and classical optimizers (prize-collecting Steiner trees, min-cost flow, a minimax for short-range fights and capture/defend races)" ([blog][g-blog]): a plan layer above classical solvers, the shape of bet C.
- The 15.4-million-parameter Generals.io network is about 400 times larger than what fits in our bot (the other two papers' network sizes were not read): with about 38,500 characters free (the audit) and about 15.9 bits per character ([utf16-packing.md](../../../docs/research/utf16-packing.md)), the ceiling is roughly 38,000 weights of 16 bits, fewer with code to read them; PED's network had 8,981 ([2019 #42][ice-42]). A learned *policy* of that strength is out of reach; a small learned *evaluation* is not.

**Small evaluations trained from search scores have a strong precedent.** NNUE, the small network that chess and shogi engines run on the CPU, is "trained to predict the output of the classic Stockfish evaluation function at 'moderate' search depths", which makes it "a search depth multiplier" (search summary of [NNUE][nnue-wiki]). It has been carried to Chinese chess and chess variants. A 2024 study of NNUE datasets found that "collecting random position/score pairs results in suboptimal training", and that the data should hold "quiet" positions, with no pending capture or check ([Tan and Watkinson Medina 2024][nnue-data]). This rule does not carry over as it stands: from game turn 5 or 6, nearly every Ice and Fire position has a cut available to one side or the other, so a filter on "no cut pending" would keep almost nothing (the owner, 2026-12-10). What carries over is its reason: a static evaluation is reliable only where it agrees with a short search. Two forms could fit this game, both to be measured, neither tested:

- resolve rather than filter: train on the positions our search evaluates, the end of our turn after the opponent's reply has been played, as chess resolves captures before it evaluates;
- filter by size rather than presence: drop the positions where a one-turn search moves the static evaluation by more than a margin, the margin set on the area bank.

Either way E118's teacher would label the positions. This is bet A's form, from outside games.

**Other leads, not read in full:**
- Lux AI Season 3 (Kaggle, NeurIPS 2024): a 9th-place solution imitated top teams' matches with a U-Net and assigned actions to units by minimum-cost flow ([slides][lux3-9], search summary). The winners' write-ups of Seasons 2 and 3 were not found.
- Halite IV and Lux AI Seasons 1 and 2 (Kaggle): the search found no winner's write-up; a summary claims machine-learning bots placed 5th and 8th in Halite IV, from a repository it did not name clearly, so it is not counted here.
- Stratega and Tribes, research platforms for turn-based strategy games with many units: MCTS that orders units, one unit per tree level, and state abstraction limited in size ([Xu, Perez-Liebana and Dockhorn 2024][scsa], abstract read). These would matter only if we changed search family.
- General frameworks (Gymnasium and PettingZoo, used by the Generals.io environment; Stratega; Tribes) are sources of methods for us, not tools: our engine already plays the game, and a framework would mean porting the rules.

## Our own earlier attempts that bear on the bets

From [the journal](../journal/README.md):
- E007 kept 20 gold after each middle-game turn: −15.9 Elo. E113 counted held gold less at turns 9 to 14; E115 counted it more in every turn: both lost in screening. Three fixed changes to how our bot values gold, each close to a 2019 form (a reserve, a weight by turn, a weight), lost; this does not show that no macro layer helps, only that one would have to read the position to be worth trying.
- E116 fitted the evaluation's 17 weights on the outcomes of 4,798 self-play games and shipped (+7.9 Elo at a quarter of the way). E118 found an offline teacher, our search re-ranked after a whole turn of ours per reply, +92.9 Elo over today's search. A learned evaluation would distil that teacher: this is bet A as the audit states it.

## Verdicts on the bets

- **A, a distilled evaluation: unknown, with support in kind.** A small learned evaluation won Winter 2024, a grid territory game, inside the size limit ([W24][w24-1]); no top-25 player of Ice and Fire who wrote a post-mortem used one, and the only learned bot described ranked 27th by imitation ([#42][ice-42]). No source tests distillation from a deeper search in this game; the article lead warns that ranking errors pile up under search, which argues for a ranking loss. Outside CodinGame, small evaluations trained to predict search scores (NNUE) are the standard in chess and shogi engines, and their data must hold positions the evaluation can be expected to match, which in chess means quiet positions ([NNUE dataset study][nnue-data]); this game has almost none after turn 5 or 6, so the data rule would have to be rebuilt for it; the large learned agents of Generals.io and microRTS do not fit our size limit. The gate the audit sets, a check on positions before any SPRT, is the right one.
- **B, a faster core: no evidence that it helps in play; the 2019 sources point the other way, and the question is not tested here.** Some 2019 top bots used a few milliseconds or a part of the 50 ([#10][ice-10], [#33][ice-33], [#34][ice-34]), but their designs differ from ours, which spends its 45 ms; E119, a deeper step inside our time rather than a faster core, found no gain. Speed is supported for testing throughput ([#30][ice-30]; Agade's arena, [GitC][gitc-1]) and would matter if bet A needs inference time.
- **C, a macro-decision layer: supported that top bots decide saving against spending above the action level; unknown in the form that would help us.** Most 2019 top posts describe some form of it ([#5][ice-5], [#30][ice-30], [#34][ice-34], [#41][ice-41], [#45][ice-45], [2020 #2][wt-2]), but in fixed forms close to ones that lost in screening or SPRT on our bot (E007, E113, E115). The related games point to state-aware forms: a fitted trade-off ([F22][f22-1]) or a rollout per macro option ([GitC][gitc-1]). Generals.io's best hand-built bot was a cascade of about thirty plans over classical solvers ([blog][g-blog]). The study the audit plans before C should measure, on the area bank, whether a macro choice made by a rollout or a fitted model beats today's choice in the positions where we lose to the top players.

## Limits

- Not read: delineate's Troll Farm write-up (a gist; `gist.githubusercontent.com` is not allowed by this session's network); MSz's Winter 2024 write-up (2nd place); the Winter Challenge 2026 "SnakeByte" thread, which the search showed with no strategy posts; the dev.to post on Troll Farm.
- reCurse's Winter 2024 gist was read by an agent through a fetch tool that summarises pages; the quotes from it are exact phrases that tool returned, cross-checked against his own forum answers ([#81][w24-81]).
- The articles of the section "Research articles" were seen only as search summaries. Kaggle's discussion pages and battlecode.org were not reachable from this session; Battlecode was not covered.
- The rules of the related games were taken from their post-mortems, not from their statements.

[ice]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722
[ice-5]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/5
[ice-10]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/10
[ice-21]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/21
[ice-25]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/25
[ice-30]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/30
[ice-33]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/33
[ice-34]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/34
[ice-41]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/41
[ice-42]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/42
[ice-45]: https://forum.codingame.com/t/a-code-of-ice-fire-feedbacks-and-strategies/105722/45
[wt]: https://forum.codingame.com/t/debriefing-winterthrone2020-code-of-ice-and-fire/186956
[wt-2]: https://forum.codingame.com/t/debriefing-winterthrone2020-code-of-ice-and-fire/186956/2
[f22-1]: https://github.com/delineate/cg-2022-fall-challenge-strategy
[f22-2]: https://forum.codingame.com/t/fall-challenge-2022-feedbacks-strategies/199055/2
[f22-4]: https://forum.codingame.com/t/fall-challenge-2022-feedbacks-strategies/199055/4
[f22-13]: https://forum.codingame.com/t/fall-challenge-2022-feedbacks-strategies/199055/13
[f22-14]: https://forum.codingame.com/t/fall-challenge-2022-feedbacks-strategies/199055/14
[f22-41]: https://forum.codingame.com/t/fall-challenge-2022-feedbacks-strategies/199055/41
[f22-45]: https://forum.codingame.com/t/fall-challenge-2022-feedbacks-strategies/199055/45
[w24-1]: https://gist.github.com/reCurs3/fea106bea9c55389706e959b97f956c0
[w24-66]: https://forum.codingame.com/t/winter-challenge-2024-feedback-and-strategies/205711/66
[w24-74]: https://forum.codingame.com/t/winter-challenge-2024-feedback-and-strategies/205711/74
[w24-76]: https://forum.codingame.com/t/winter-challenge-2024-feedback-and-strategies/205711/76
[w24-80]: https://forum.codingame.com/t/winter-challenge-2024-feedback-and-strategies/205711/80
[w24-81]: https://forum.codingame.com/t/winter-challenge-2024-feedback-and-strategies/205711/81
[w24-95]: https://forum.codingame.com/t/winter-challenge-2024-feedback-and-strategies/205711/95
[gitc-1]: https://github.com/Agade09/Agade-Ghost-in-the-Cell-Postmortem/blob/master/Agade_GitC_Postmortem.md
[cr-12]: https://forum.codingame.com/t/code-royale-cc03-feedback-strategies/30903/12
[cr-16]: https://forum.codingame.com/t/code-royale-cc03-feedback-strategies/30903/16
[cr-23]: https://forum.codingame.com/t/code-royale-cc03-feedback-strategies/30903/23
[tf-11]: https://forum.codingame.com/t/spring-challenge-2026-troll-farm-feedback-strategies/208241/11
[tf-15]: https://forum.codingame.com/t/spring-challenge-2026-troll-farm-feedback-strategies/208241/15
[tf-23]: https://forum.codingame.com/t/spring-challenge-2026-troll-farm-feedback-strategies/208241/23
[tf-26]: https://forum.codingame.com/t/spring-challenge-2026-troll-farm-feedback-strategies/208241/26
[tf-31]: https://forum.codingame.com/t/spring-challenge-2026-troll-farm-feedback-strategies/208241/31
[a-boot]: https://arxiv.org/pdf/1901.10706
[a-distil]: https://www.researchsquare.com/article/rs-10631240/v1
[a-he]: https://project.dke.maastrichtuniversity.nl/games/files/msc/Roelofs_thesis.pdf
[a-elastic]: https://qmro.qmul.ac.uk/xmlui/bitstream/handle/123456789/88921/Perez-Liebana%20Elastic%20Monte%20Carlo%20Tree%20Search%202023%20Accepted.pdf?sequence=2
[a-neufeld]: https://opendata.uni-halle.de/bitstream/1981185920/35893/1/Neufeld_Xenija_Dissertation_2020.pdf
[g-agi]: https://arxiv.org/abs/2507.06825
[g-super]: https://arxiv.org/abs/2606.23348
[g-blog]: https://kam.mff.cuni.cz/~straka/blog/generals.html
[mrts]: https://arxiv.org/abs/2402.08112
[nnue-wiki]: https://en.wikipedia.org/wiki/Efficiently_updatable_neural_network
[nnue-data]: https://arxiv.org/abs/2412.17948
[lux3-9]: https://speakerdeck.com/player/0671ff5ac7384b8ea6dc836183559c77
[scsa]: https://arxiv.org/abs/2408.06202
