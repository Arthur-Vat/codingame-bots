---
id: E229
date: 2027-01-01
pull_request: "#562"
parent: ice-and-fire-v057
hypothesis: "Land cut off that a training touches again comes back for free, which v057's chains, cuts and networks' inputs do not know; a bot that knows it wins HQs and makes cuts that v057 misses, and networks that see what each side can really take judge better."
short: "Climbs that disregard the opponent's replies and mends that count them, networks that see what half the gold can take, what stands beside what and the map's shape, and land cut off that comes back at no cost, over `ice-and-fire-v057`"
change: "The climbs that make plans no longer look at the opponent's replies; the mends of the best plan, the attacks on it and the last choice do, and a plan's value before any reply counts for 40% of a mend's score and 33% of a finished plan's. A try too weak before any reply is not tried against them. New networks see 83 bitboards of facts, not 51. Land cut off costs nothing once joined again, in the chains and the cuts. The networks alone name one of the plans that the short games compare. The correction counts 1.25 times as much. The beam, the tie break, the credit for removed units and the order of the tries after turn 6 are gone."
release: ice-and-fire-v058
sprt: accepted
elo: +81.1 [+52.2, +111.1]
pairs: 240
full_time: +81.1 [+52.2, +111.1]
screening: "+86.9 [+81.6, +92.3] over 8,000 pairs, the judgement (ADR 0073, run 53278983276)"
decision: promoted
cg_rank: "Legend, 1st of 114 (1st of 965 overall), score 41.89, ranking ended 2027-01-02: submitted through the API on the owner's approval (submission 42177572, SHA-256 3b274de06f7ab82bf566f8968795b7f39e03702df7d3fa022185b599fb1f51f8); 131 of its 160 ranking games won"
---

The goal, the owner, 2027-01-01: "could you do a deep review of the latest release to identify potential bugs? Also check if there are still area for improvement regarding the specific hardware on codingame. And keep iterating on other topics and stacking improvements. The goal is +80 elo again", over `ice-and-fire-v057` at the judgement (8,000 pairs, [ADR 0073](../../../docs/adr/0073-campaigns-judged-by-a-fixed-size-run.md)).

## In short

- **The judgement: +86.9 [+81.6, +92.3] over v057,** in 8,000 pairs (run 53278983276), for a goal of +80. It answered late in 63 of 16,000 games, v057 in 53.
- **The bot: b0757c091** (`tuned`), 97,580 characters.
- **Climbs that disregard the replies, the largest gain.** A climb against the worst reply known defended an unfinished plan from replies that the rest of the plan would answer. Now climbs propose plans and mends correct them: +47.7 to +63.0 over v057, then +79.8 once tries too weak before any reply are dropped first (4,000 pairs each, ± 7.5).
- **Networks that see more:** what half the gold can take, what stands beside what, the map's shape. With the corrected land rule, +37.1 ± 5.2 over v057 (8,000 pairs). Their own share is not measured apart.
- **One real bug, found by the owner's request for a review:** land cut off comes back for free once joined again. In the chains and the cuts alone its repair gives +7.2 [+0.3, +14.1].
- **Less code:** the beam, the tie break, the credit for removed units and a second order of the tries brought nothing that the games could show; without the beam and the last two the bot is 1,709 characters shorter.
- **Settings found by studies of 69,000 to 252,000 games,** half of them against the older search since study 4508, so that a setting cannot gain only against its own copy.
- **Dropped after a fair try:** training through the rounding and finer sums (-14 ± 7), networks trained beside the hand-made formula (some -40), play by risk, joined plans and replies, cheaper last checks, pairs of actions (+2.3 ± 3.5, not established).
- **Over the older releases,** reported only, 4,000 pairs each: v056 +157.3 [+149.3, +165.5], where v057 has +80.6 [+73.2, +88.2] on the same maps (run 53280750283); v055 +230.3 [+221.2, +239.7], where v057 has +163.9 [+155.8, +172.1] (run 53282328576).

## The review of v057

**One real bug: land cut off comes back for free.** A side's own cells that were cut from its HQ are active again as soon as one training or step joins them to it. `flood_from`, `first_step`, `Reach::new` and the cut finder made the side pay for each of them, as if they were neutral.

| In v057's games against itself | Turns |
|---|---|
| Played | 7,072 |
| Could take the HQ at once | 152 |
| Of these, missed by the quick test | 33 |
| found by the climbs all the same | 18 |
| put off to a later turn | 15 |

One of its 22 lost ranking games was lost to this (957997896, against Yizhi1026).

The owner saw another in the studio (2027-01-01: "In an offline game an obvious cut was missed by red, why?"): v057 lost in 16 turns to v054, seed 8836126229. Blue's land in the top right was cut off; four trainings at the centre joined it back, and eleven more went from there along the top row to Red's HQ, 194 gold in all. Red's last turn, searched again, 20 answers at each of 300, 800, 2,000 and 5,000 tries: v057 leaves its HQ open in 80 of 80, the bot of 26d9eeb99 in none (the unit at (9,2) steps to (9,3), then a training at (9,4), for 10 of its 13 gold).

**But that turn no longer decided the game.** Played on from each turn by 26d9eeb99 against itself, 1,500 tries a turn, 24 games a line (40 for turn 16, at 500 tries):

| From | Red wins |
|---|---|
| Red's turn 10 | 6 and 3 (its own search, the move played) |
| Red's turn 12 | 15 and 15 |
| Blue's turn 12 | 10 and **0** |
| Red's turn 13 | 1 and 0 |
| Red's turn 16, with the defence | 0 of 40 |

Blue's turn 12, one unit driven to (9,2), an empty corridor to Red's HQ, won at once; Red had just spent 50 of its 59 gold. The same plan without its last training, a level-2 unit at the front, wins 21 of 40 against that move where the plan played wins 0, and 11 of 40 against Blue's own search (24 for the plan played), so neither is safe. The search still put Blue 51 points behind with that move. The likely reason, not checked: the HQ is 11 trainings away and Blue has 94 gold at its next turn, so the threat is two turns off, and the networks are shown what each side can take in one.

**Four small flaws in how replies are kept,** each a switch of study 4483:

- the best score so far is not lowered when the memory learns a worse reply;
- the plan that is mended is not always the best one;
- the memory keeps replies that no longer apply, and can drop the one that lowers the best plan;
- a near tie counts a reply that the memory and a plan share twice.

**Not a bug, maybe a loss:** what the side to act can take is counted with its income of the turn, which is in its gold already. The networks learned with it. 300 games were checked without a panic.

**In games** (run 53117442022, 4,000 pairs each, over v057):

| Variant | Elo |
|---|---|
| The land comes back in the chains, the cuts and the networks' inputs | -12.7 [-19.8, -5.6] |
| In the chains and the cuts only | **+7.2 [+0.3, +14.1]** |

The likely cause, not proven: the networks learned from the wrong inputs, and read right ones badly.

## Networks that learn from corrected inputs, without new games

A stored position holds the whole board, the gold, the incomes and the turn, so the bot can find its inputs again: the mode `reknow` of the analysis build. With the old rule, 48,945 positions come back bit for bit. With land that comes back, 34% change. A change of inputs can thus be tried on the games already played; the teachers read the old inputs, the student the new ones.

## CodinGame's processor

A virtual Haswell with 256 KB of second-level cache. What was tried gives the same answers on 100 positions:

| Change | Result |
|---|---|
| One row added for a change of a cell, for two | 4% slower here, 1% more cycles in a model of CodinGame's caches: dropped |
| Unit ids on 16 bits, a state 288 bytes smaller | 0.4% faster, within the noise; ids can be large on CodinGame: dropped |
| AVX2, SSE4, `popcnt` | 3 to 7% faster, some +4 to +8 Elo (an estimate); needs `unsafe`, so a decision record: not done |

The rounding and the unpacking seen in profiles happen once, in the first turn, which has a second.

## How v057 loses

**Its 22 lost ranking games:** most turn in one turn of the middle game (turns 11 to 17), on a large cut that our search did not foresee. 21 of the 22 end with our HQ taken.

**The release's check** finds 64 large misses (4.1%) in 1,573 normal turns, as before; the corrected rule changes it little (63).

**What finds the replies missed.** In the 44 undecided turns of its ranking games where the opponent's answer cost 50 points more than our replies said, this search was asked again, alone, for the plan that was played:

| Search for the opponent | As bad as the real answer |
|---|---|
| The replies searched for each plan | 9% |
| The same, mended until nothing is found | 27% |
| A whole search, 300 tries | 23% |
| 1,200 tries | 34% |
| 10,000 tries | 50% |
| A climb from the first command really played | 34% |
| from the first two | 59% |

So they are mostly a matter of tries, not of a kind of reply that the search cannot make. More thorough replies were tried in games in E225 and cost as much as they gave.

**Two cuts at once** (a path of the cut finder and a separate training): better than the best path in 2 positions of 200: dropped.

## Which repairs gain: study 4483

Run 53118840736, 164,230 games, every switch drawn at random for each side. Elo over the switch off, ± 2.4:

| Switch | Elo |
|---|---|
| Cuts go on from the land they bring back | +17.6 |
| Chains that win take land cut off as free | +3.9 |
| The reply that lowers the best plan stays in the memory | +3.5 |
| The same land in the reaches the networks read, as they were trained | -16.3 |
| The best score follows the memory; its own replies choose the plan mended; kept replies measured again; a shared reply counts once | -0.1, -2.8, +1.4, +0.2 |

Cuts and chains together: +21.5 ± 3.4 here, but +7.2 [+0.3, +14.1] in a direct match (run 53117442022). The direct match counts; in the study's 5,120 games played under its conditions they give +16.3 ± 9.5, so chance may explain the gap.

## Ideas from other engines (2027-01-01)

*Evolution over a turn* ([Justesen et al. 2017](https://researcher.itu.dk/ws/files/82456662/justesen_tciaig17.pdf)) makes a turn from two others; our search never did. Two plans joined (one's commands on one side of a line from HQ to HQ, the other's on the other side), at 1,000 tries on 880 positions of v057's ranking games: better than the plan chosen in 118 turns against 80 for the mends, at the same number of tries; +0.51 ± 0.36 points a turn over them. Climbing on pays only when the joined plan already beats the best one (9.5 points per 100 tries, else about 0.5).

*Two known replies joined in the same way* hurt the chosen plan more than every reply found in 98 of 720 turns, by 50 points or more in 14, for about 100 scores. Both are switches of study 4484 (branch `claude/ice-and-fire-e229-halves`, commit 87d01362e).

*Stockfish 19* ([announcement](https://stockfishchess.org/blog/2026/stockfish-19/)) adds pairs of pawns as inputs, and retires its small network. Here the large network alone was about 15 Elo below the two (E225). Weights trained already rounded were not tried.

*Weights in 8 bits* would halve the table that the large network reads. Dropped on a simulation, before any game: over the rows that three turns of 1,000 tries read, the processor's second cache (256 KB, two thirds of it free) misses 1.1 of a row's 12 lines today and 0.2 in bytes. That is about 2% of the time at most, before the cost of rounding, as SSE2 adds no bytes to 16-bit sums. Halves of rows shared between a cell and its mirror images: under 1%.

*What stands next to what* (branch `claude/ice-and-fire-e229-pairs`, commit c0aa37adf): 16 more bitboards, eight facts for either side, trained as the networks with the gold alone. Of an active cell, the strongest enemy unit beside it (level 1, 2, 3); a unit of level 1 or 2 beside one that can take it; a tower beside a unit of level 3; an active cell, then a free one, beside a strong unit of the side. A bitboard costs about 470 characters in both networks: 6 fit in what is left, 18 without the correction.

## Networks that read the right land and the right gold

The networks trained again on the same games with the inputs corrected (run 53120032211) play on the fix, 4,000 pairs each over `ice-and-fire-v057` (run 53128067963):

| Variant | What its networks read | Loss aside, large and small | Elo over v057 [95%] |
|---|---|---|---|
| joined (97094f2c1) | Land cut off comes back at no cost | 0.4450, 0.4519 | +21.9 [+14.6, +29.3] |
| **alone** (ebbf778b7) | The same, and the side to act takes what its gold pays, its income of the turn no longer counted twice | **0.4435, 0.4504** | **+30.6 [+23.4, +37.8]** |

Its large network is one training where v057's is the mean of two, and its correction is still v057's. Hence two more trainings:

- **A second large network** (run 53131248025) is as good alone, and its mean with the first is no better than either (0.4731 against 0.4726 and 0.4742 on 2,096 positions aside): dropped.
- **The correction trained again,** on these inputs and beside these networks (run 53131233635, two seeds that end alike), takes the loss from 0.4248 with v057's to **0.4210**, and that of threatened positions from 0.3454 to 0.3204: v057's did harm there (0.3255 without any).

## What the networks could also see

Each a pair of trainings that go on from v057's networks, on the same games and seeds as `alone`, judged on the same 380,412 positions aside:

| What is added | Large | Small |
|---|---|---|
| Nothing (`alone`) | 0.4435 | 0.4504 |
| What half of the gold takes, 8 boards (run 53126649321) | **0.4425** | 0.4491 |
| The same for 30 gold, in place of the whole reach | 0.4436 | 0.4502 |
| What two turns of gold take (run 53127958517) | stopped | 0.4497 |
| What stands next to what, 16 boards (run 53131115659) | 0.4421 | **0.4484** |

The reach of half the gold comes from the same search as that of all of it, and the kind of a cell has room for it: about 1% slower. To see which boards count, the loss of a trained network with one of them emptied: the mines that can be taken, the strong units with nothing to take and the mine spots add 0.0001 to 0.0007, so they can go, which makes room for most of the new ones; the units of each level, the mines and what the towers guard add 0.03 to 0.06.

**In games, half of the gold adds nothing:** the bot with these networks (2122bd06a) is at +21.0 [+13.7, +28.4] over v057 (run 53139627884, 4,000 pairs), where `alone` is at +30.6 [+23.4, +37.8], and it is as fast. A lower loss, by 0.001, does not show in games here, as with the third round of E228. Both with the new correction: run 53140934996.

**Both sides' chain searches side by side: no gain.** Each score searches the cheapest chain of each side, a quarter of its instructions. Written on pairs of words (branch `claude/ice-and-fire-e229-floods`, afa72f67a), the compiler does both sides at once in SSE2 registers, without `unsafe`: one step takes 131 instructions for both, where one side alone took about as many. The answers are the same on 180 positions, but the whole search takes 1% more time (four timings each, mixed).

**The new correction hardly shows in games either** (run 53140934996, 4,000 pairs each over v057): `alone` with it (6fa7666d2) is at +33.1 [+25.9, +40.4], +30.6 without; half of the gold with it (9ffa5427d) at +21.1 [+13.8, +28.4], +21.0 without. Together the two networks that see half of the gold lose 10.8 ± 7.3 Elo to those that do not, with a loss 0.001 lower: the loss on positions aside no longer says which network plays better.

## Two plans joined, two replies joined: no gain

Study 4484 (run 53134096654, commit 87d01362e), stopped at 24 parts of 36 since nothing stood out, 80,652 games:

| Setting | Elo over today's way |
|---|---|
| Two plans joined, climbed on from when that beats the best plan; or is at most 10 points below it | +2.8 ± 4.2; -0.5 ± 4.2 |
| Two replies joined against each new best plan; the plan chosen; both | +0.9, +0.6, +0.1, each ± 4.8 |
| The reply that lowers the best plan stays in the memory | +1.1 ± 3.4 |

## The order of the tries and of the replies

The owner's question. On 180 positions, turns of full length (branch `claude/ice-and-fire-e229-order`), 3,969,486 scores against replies were asked:

- **Replies: nothing left.** A try of ours that is refused asks 1.03 replies on average (1.12 on the speed bank): the first one asked refuses it nearly each time.
- **Actions: 11% of these scores at the very best.** In the climbs, the actions that win their step ask 29% of the scores, those that were the best for a while and then beaten 8%, those refused 20%. With each winner tried first, the climbs would ask 45.1% in place of 56.5%. At 87 Elo a doubling of the time that is some +12 to +15 Elo for a perfect order, which no rule gives.

## Does the network miss something of the map?

The owner's question, 2027-01-01: maps change with every game, so does the architecture need something for it? Checked on 146,678 positions of 4,261 maps that no training saw (four parts of run 53062664103, games kept aside), with the large network of `alone`. What it says was fitted again with each measure beside it, on half of the maps, and read on the other half.

*Of the map:* its cells, detours, cells that cut it, width halfway between the HQs, neighbours a cell, mine spots, those near the HQ. All seven together take -0.0003 ± 0.0005 off the loss, so nothing. Scores deserve some 4 ± 2% more weight on a more open map (one standard deviation), which is worth +0.0001 ± 0.0004.

*Of who holds its narrow places:* land, and units and towers, on the shortest ways between the HQs, in corridors one cell wide, and on those of them that cut the map (rare: 0.03 a map). None takes anything off (-0.0002 to 0.0000, each ± 0.0001 to 0.0004).

**This test is too blunt to conclude.** The owner then noted that which cells touch depends on the map too. The same fit, given how many cells of each kind have at most 2, 3 or 4 real neighbours, takes -0.0001 ± 0.0003 off. But given pairs of cells side by side it takes -0.0001 ± 0.0001, when trainings with such pairs take 0.0014 to 0.0020 off. A few sums over the board do not show what a network makes of an input at each cell.

**So a training decides** (branch `claude/ice-and-fire-e229-shape`, commit 150998bb0): eight more bitboards beside the neighbours' and half the gold's, the cells with at most 2 real neighbours and those with 3, under each side's active land and the free cells, and the units of each side on the former. To compare with the same training without them (run 53140917642, small 0.4479). A cell's number of neighbours never changes in a game, so these inputs would cost the bot no time: each cell's rows are chosen once, at the start.

## How much each part of the evaluation should count (study 4485)

Run 53143243535 (branch `claude/ice-and-fire-e229-tune`, commit 87e82e0f8, seed 4485): 109,977 games between settings drawn at random, equal time, on `alonec`. Elo over its settings, each ± 3.6:

| Setting | Today | Tried |
|---|---|---|
| Correction up to turn 6, % | 67 | 40: -1.1, 100: +3.0 |
| Correction on turns 7 to 12, % | 40 | 70: +2.8, 100: -5.0 |
| Correction after, % | 60 | 30: -11.8, 100: -10.8 |
| Formula up to turn 8, % | 80 | 40: +1.0, 120: -17.0 |
| Formula after, % | 25 | 0: -20.0, 50: -31.2 |
| Large network's weight | 2 | 1: -4.4, 4: -2.7 |
| Margin of the first guess, % | 100 | 70: -1.9, 140: +1.5 |
| The formula's pressure term, % | 100 | 50: +2.0, 200: -26.6 |
| Its threat term, % | 100 | 50: -1.0, 200: -7.6 |

**Nothing gains for sure, so nothing changes.** The formula still earns its place late in the game, though it counts for a quarter there: without it the bot loses 20 Elo, in spite of the 5 to 6% of the time that it takes.

## Neighbours, half the gold and the map's shape: the losses

Each network trained as `alone`'s, 40,000 steps, seven old bitboards left out from the third row on (15, 26, 27, 47 to 50); loss of the result on 380,412 positions of games kept aside:

| Inputs added | Large | Small | Run |
|---|---|---|---|
| None (`alone`, every old one kept) | 0.4435 | 0.4504 | 53120032211 |
| What half the gold can take, 8 boards | 0.4425 | 0.4491 | 53126649321 |
| What stands beside what, 16 boards | 0.4421 | 0.4484 | 53131115659 |
| Both | 0.4418 | 0.4479 | 53140917642 |
| Both and the map's shape, 8 more | not trained | **0.4469** | 53148555833 |

**The map's shape does say something** (the owner's idea): 0.0010 less, most of it up to turn 12 (0.0013 to 0.0015), at every checkpoint of a training from the same start and seed. The quick fit above had not seen it. How much another seed would move the loss was not measured.

*In the bot* (branch `claude/ice-and-fire-e229-kinds`): all 83 boards fit in the 16 digits of a cell's kind, the mine spots and the shape being read once a game. With its rows made, it searches as fast as before (59 to 61 tries a ms, both). Packed in steps of 0.002 and 0.0022 in place of 0.001 and 0.0015, the networks with both kinds of inputs take some 28,000 characters, as many as `alone`'s, for about one more point of rounding.

**With every input and none left out**, old or new (83 bitboards, the map's shape too):

| Inputs | Large | Small | Runs |
|---|---:|---:|---|
| The gold alone (for comparison) | 0.4435 | 0.4504 | |
| Half the gold and the neighbours, every old board kept | 0.4415 | 0.4476 | 53152285476, 53153065084 |
| The same with the map's shape | **0.4408** | **0.4466** | 53157344484, 53159029077 |

The large one's entropy is 0.4411, its calibration error 0.35% and 91% of its gradient was noise at the end; the small one's 0.4448, 0.39% and 66%. Packed in steps of 0.0022 and 0.0025 (4.2 and 6.5 points off) they make a bot of 99,558 characters (branch `claude/ice-and-fire-e229-stack-all`, 6030245e7), which makes 32.0 tries a millisecond where the bot with the gold alone makes 34.2: more cells are of another kind from one position to the next.

## Why half the gold lost in games (study 4486)

Run 53144274044 (branch `claude/ice-and-fire-e229-nets`, commit cef126557, seed 4486): 119,569 games, equal time, between five sets of networks and three corrections in one bot. Elo over the networks of `alonec` and its correction:

| Networks, correction | Elo |
|---|---|
| The same without four old bitboards (26, 27, 49, 50) | **-6.3 ± 4.4** |
| Half the gold, every old bitboard kept | **+6.9 ± 4.4** |
| Half the gold without these four (`halfc`, which lost its screening) | +1.2 ± 4.4 |
| The large network of a second training | -3.1 ± 4.4 |
| The correction of a second training | -0.1 ± 3.4 |
| No correction | **-50.9 ± 3.4** |

**The bitboards left out to make room took back what half the gold brings.** They say which mines can be taken, and which strong units have nothing to take next to them. They had been chosen for the little that the loss gains from them: another case where the loss does not tell what wins. From here on no old input is left out; room comes from coarser steps.

## Half the gold and the neighbours together: studies 4487 and 4488

Runs 53155447687 and 53159344723 (branch `claude/ice-and-fire-e229-kinds`, commit 03283ced9, seeds 4487 and 4488): 198,484 games, equal time, four sets of networks drawn at random in the same bot, every old bitboard kept. Elo over the networks of `alonec`:

| Networks | Study 4487 (121,026 games) | Study 4488 (77,458) | Both |
|---|---|---|---|
| Half the gold | +0.7 ± 3.9 | +5.2 ± 4.9 | +2.5 ± 3.1 |
| Neighbours | +3.8 ± 3.9 | +3.2 ± 4.9 | +3.6 ± 3.1 |
| **Both** | +13.4 ± 3.9 | +10.1 ± 4.9 | **+12.1 ± 3.1** |

**Together they bring more than one by one,** in two independent studies. Cells say more with the new inputs, so more of them differ from one position to the next; to count 60% of them when guessing whether the large network is needed changes nothing: -1.4 ± 2.2.

## The bots with both new inputs, in games

Screening 53171815613, over `ice-and-fire-v057`, 4,000 pairs each:

| Bot | Elo over v057 | Timeouts, its own and v057's |
|---|---|---|
| `all` (6030245e7): every old bitboard kept | +29.9 [+22.6, +37.2] | 63, 32 |
| `both` (b6d9914eb): seven old ones left out | +17.4 [+10.1, +24.7] | 50, 25 |
| `alonec` (6fa7666d2), the gold alone, in an earlier screening | +33.1 [+25.9, +40.4] | 36, 42 |

**The new inputs gain nothing in games yet, and lose more of them on time.** They make the bot ask for twice as many rows: 8,000 to 29,600 a game against 4,700 to 12,600. Past 32,768 rows, about turn 30 to 35 of a side, a table of more than 25 MB moved in the middle of a turn; past 65,536, a new kind of cell counted for nothing, without a word. Commit ef1a95570 gives the table its full size at once and forgets the rows when it is full. It is not screened yet.

**Correction (found later the same day): `all` played without half the gold.** The packing measures, on some positions, what each bitboard's weights multiply, to give them their digits. It read positions stored without the new bitboards, so those of half the gold seemed always empty, and all their weights were rounded to 0. On positions that hold them, the bot's networks were 9.5 points (large) and 12.4 (small) from the trained ones, in place of 4.4 and 6.7; the loss rose from 0.4315 to 0.4324 and from 0.4370 to 0.4401 before any rounding. `both` was packed rightly (packed again, the file is the same). The trainer now refuses to pack on positions where a bitboard is always empty. The bot packed rightly is 26d9eeb99, in screening.

On 24 whole games played again, `all` makes 4,999 tries a turn against 5,462 for `alonec` (ratio 0.930 ± 0.055): its rows cost 1.51 ms a turn against 0.69.

**Muon in place of AdamW, small network** (run 53166510955): 0.4463 against 0.4466, entropy 0.4444, calibration error 0.43%, 77% of the gradient noise at the end. Too little to count as a gain.

**The same for the large network** (run 53172718130): 0.4408, as with AdamW; entropy 0.4410, calibration error 0.40%, 93% of the gradient noise at the end, threatened positions 0.3404. **Dropped.**

**The correction trained on beside these networks** (run 53168153430, an hour each): 0.4194 on the positions kept aside, from 0.4196 for the bot's present one and 0.4267 without any. To read also what half the gold can take: 0.4194 too. The present one stays.

## A network that writes its rows, and what rounding costs

**Boards of its own** (idea 1 above). The first layer gets 16 more boards, which the network makes itself: what a cell counts for in each is a sum over the facts true of the cell, kept only above 0. Small network, run 53167530638: loss 0.4445 (entropy 0.4440, calibration error 0.42%, 66% of the gradient noise at the end, 0.3419 on threatened positions), against 0.4466 without. No other change since the inputs themselves took as much off.

**The rounding costs as much.** On 41,575 positions kept aside of v057's games, packed as the bot has them:

| Network | Characters | Loss, not rounded | Loss, rounded |
|---|---|---|---|
| small, `all` | 10,481 | 0.4370 | 0.4389 |
| small, with its own boards | 11,830 | 0.4352 | 0.4379 |
| large, `all` | 18,659 | 0.4315 | 0.4321 |

**So the training now goes on through the rounding:** at each step the slopes are taken at the rounded weights and move the weights before rounding, so that they learn to make up for it. With 1,000 steps on one file of games, in the session (15 seconds), at steps of 0.006, twice as coarse:

| Network | Characters | Loss, rounded |
|---|---|---|
| small, `all` | 8,137 | 0.4372 |
| small, with its own boards | 9,048 | 0.4362 |
| large, `all` | 13,856 | 0.4320 |

Better than the bot's networks in both, in 22,904 characters in place of 29,045. The trainings on all the games are under way. Longer ones on that single file begin to learn it by heart (0.4390 after 6,000 steps).

**Two ways that do not shrink the networks:** to turn the axes of the first layer's table saves 1,111 characters, less than the turn costs; to cut it to 64 directions of 83 ruins them (small 0.4370 to 0.4741, large 0.4314 to 0.4510).

**The bot's own arithmetic blurred the output too.** A position adds up some hundred rows, each rounded to 1/256. Against the trainer's outputs on 107 positions, the large network was 2.0 points off and the small one 4.2. Nearly every unit's sum stays below 5, where 16 bits held 128: with 2,048 steps for 1, the gaps fall to 0.7 and 1.0 points, at no cost in time. Both tests that the new networks failed now pass as they are, `a_packed_network_gives_the_training_s_output` because this gap was what it measured.

**What a row costs now.** A kind of cell's factors are made once a game (some 3,400 kinds), and a row from them (some 19,500). On 24 games played again, rows take 2.1 ms a turn in place of 1.3, and the tries fall by about 2%, within the noise of that measure (0.994 ± 0.050). What a network makes of a kind is then nearly free, so a small network with 48 boards of its own is in training.

**In games, the bot with all of this is worse than the one before** (run 53188708803, 4,000 pairs each over v057, on the same maps):

| Bot | Elo over v057 [95%] | Late answers, v057's |
|---|---|---|
| `seen` (26d9eeb99): `all`, its packing fault corrected | +38.4 [+31.0, +45.8] | 36, 39 |
| `fine` (999978d60): the same, with the small network of its own boards, both trained through the rounding, the finer sums | +21.0 [+13.7, +28.4] | 16, 18 |

It scores the 400 positions played out better all the same: -0.0035 [-0.0055, -0.0015] of loss against `seen`. Looked for on 13,641 positions that searches asked about:

- *Sums that leave their 16 bits:* none. With steps four times larger, which would need sums four times further, no score moves by more than 13 points.
- *The small network's guesses,* which stand for the score far from the bounds: as far from the whole score as `seen`'s (10.8 points rms in turns 7 to 12 for both, 19.3 against 18.6 in turns 13 to 20).

Two causes are left, each with its bot in games (branch `claude/ice-and-fire-e229-split`): `arith`, the new code with `seen`'s networks, for the sums and the speed on GitHub's machines; `round`, both networks trained through the rounding, without boards of their own. Its steps are twice as coarse, and a loss over whole positions may not see what they do to two plans that differ by a few cells.

The first screening of these two failed before any game (run 53191905003): `arith` was over the size limit, at 102,564 characters. Its networks are now packed in steps of 0.003 (99,864 characters, commit 4a365c6da), half as coarse as those of `round`; run 53192486332.

**Meanwhile, the order within one search, offline.** A search compares positions that differ by a few cells, so what counts is their order, not the loss over whole games. `seen` played games for a minute and kept 16 of the positions that each search asked about: 5,463 searches once those with a side far ahead are left out. The reference is the mean of the two teachers, which agree with each other at 0.999; it is not the truth, and it cannot credit a network for what the teachers do not see.

| Two networks, the large one counted twice | Agreement within a search [95%] | Gap, points rms |
|---|---|---|
| Not rounded, either small network | 0.9754 [0.9744, 0.9765] | 21.9 |
| Steps of 0.0022 and 0.0025, a little finer than `seen` | 0.9742 [0.9732, 0.9753] | 22.3 |
| `round` (trained through steps of 0.006) | 0.9724 [0.9713, 0.9735] | 23.7 |
| `fine` (the same, small network with boards of its own) | 0.9723 [0.9712, 0.9733] | 23.6 |

The small network's own boards, which lower its loss from 0.4466 to 0.4445, bring no order within a search.

**The measure against the games already played.** Bots with the same search, each with its own networks, here not rounded but for the last two; a gap of 0.001 in agreement is about the width of the intervals:

| Networks | Agreement | Elo over v057 |
|---|---|---|
| `alone` | 0.9773 | +30.6, +33.1 |
| half of the gold | 0.9766 | +21.0, +21.1 |
| `both` | 0.9740 | +17.4 |
| `seen` | 0.9742 | +38.4 |
| `fine` | 0.9723 | +21.0 |

It puts the first three in the order of their games, and `fine` under `seen`, but `seen` no higher than `both`: the teachers do not see its new inputs and cannot credit them. So it can compare two roundings or two trainings of one network, not networks with different inputs.

**The coarse steps are not at fault, the training on is.** What the teachers say is lost by taking a pair's best of the 16 positions, in points, against the pair not rounded:

| Large, small | Turns 1 to 6 | All turns |
|---|---|---|
| Rounded at 0.0022, 0.0025 (`seen`: 0.0026, 0.003) | +0.01 ± 0.08 | +0.12 ± 0.14 |
| Rounded at 0.005, 0.005 | +0.07 ± 0.09 | +0.18 ± 0.21 |
| Trained through 0.006 (`round`) | +0.36 ± 0.13 | +0.40 ± 0.25 |
| Trained through 0.004, small network with its boards | +0.26 ± 0.13 | +0.48 ± 0.26 |

The networks trained on learnt from one part of the games only, in this session, and drifted in the first turns, where the pair not rounded loses 0.52 in all.

**Trained through the rounding on every game** (run 53186670793, 12,000 steps from the networks of before; the line of the small network at 0.006 was lost, its machine stopped by GitHub). Loss on the 380,412 positions set aside, with the entropy of the chances said and the calibration error:

| Network | Before rounding | Trained through it | Entropy, calibration, noise at the end | Characters |
|---|---|---|---|---|
| Large, steps of 0.006 | 0.4408 | 0.4414 | 0.4424, 0.31%, 86% | 16,081 |
| Small with its boards, 0.004 | 0.4445 | 0.4456 | 0.4460, 0.56%, 26% | 12,017 |
| The same, three times the learning rate | 0.4445 | 0.4476 | 0.4481, 0.41%, 35% | 13,207 |

On 41,575 positions of one part, rounding alone at 0.005 costs the large network 0.0030 and the small one with its boards 0.0082; this training costs them 0.0002 and 0.0014, at 0.006 and 0.004. So steps of 0.005 without training keep the order within a search but not the loss. And the first turns keep their order: the pair trained on every game loses 0.14 ± 0.11 points there more than the pair not rounded, where the one trained on a single part loses 0.35 ± 0.13. Its bot (`every`, d2118796c, 99,673 characters) plays in run 53195304261.

**The two causes apart, in games** (run 53192486332, 4,000 pairs each, over v057):

| Variant | Code | Networks | Elo |
|---|---|---|---|
| `seen` (run 53188708803) | before | not trained on, steps of 0.0026 and 0.003 | +38.4 [+31.0, +45.8] |
| `arith` | finer sums | the same, both in steps of 0.003 | +23.6 [+16.3, +30.8] |
| `round` | finer sums | trained through 0.006 on one part | +15.3 [+8.0, +22.6] |
| `fine` (run 53188708803) | finer sums | the same, small one with its boards | +21.0 |

Their scores of 96,000 positions of searches differ by 3.4 points rms, 20 at most, and the new code takes 1.016 times as long [1.011, 1.020] (speed test, run 53196260929), about 2 Elo.

On other maps (run 53195304261, 4,000 pairs each), the gap stays: `seen` +35.8 [+28.4, +43.3], `arith` +22.6 [+15.4, +29.9], and `every` +27.5 [+20.2, +34.9]. Both runs together: `seen` +37.1 ± 5.2, `arith` +23.1 ± 5.1, so 14 ± 7 Elo are lost to the finer sums or to the large network's coarser steps. The code of before with both networks in steps of 0.003 (`old3`) plays to tell which; so does `oldq`, with the large network trained through steps of 0.006 on every game.

**It is the code** (run 53200498115, 4,000 pairs each, over v057): `old3` +33.5 [+26.0, +40.9], `oldq` +24.4 [+17.0, +31.7]. The networks of `seen` and `old3` play alike in the code of before (+35.9 ± 4.3 over the three matches), and 13 ± 7 Elo worse with the finer sums, in two runs out of two. Why is not known: speed explains 2. The large network trained on through the rounding loses too, here and in `round`.

**Dropped: the finer sums, and training through the rounding.** `seen` stays the base.

## Ideas from recent papers

The owner's question (2027-01-01): are there similar optimizations, or recent papers, with new ideas? Read in their text or abstract, and compared with what is above and in E222 to E228.

**New here, in the order to try them:**

1. *A small network that writes the rows.* [Rapfi](https://arxiv.org/abs/2503.13178) (gomoku, 2025) trains a deep network on local patterns, then keeps its outputs in a table: depth in training, one reading in play. Here the row of a cell's kind is the sum of one row for each fact true of the cell, so a pair of facts says no more than both apart, but where a bitboard was made for it by hand. A row is made once, when a kind is first met, so a layer between the facts and the row would cost next to nothing for each score. To pay: some characters and a change of the trainer.
2. *Games that start where the network was most wrong.* [RGSC](https://arxiv.org/abs/2602.20809) (2026) starts training games from positions whose value was furthest from the result: +77 Elo on average over AlphaZero on three small board games; from a 9x9 Go network already well trained, 78.2% of games won against KataGo for 69.3%. Ours start from positions drawn at random from searches. To weigh the positions that surprise the search more in the loss gained nothing (E226); to play new games from those misjudged was not tried, and costs a new run of games.
3. *The optimizer.* On 17 tables of data, [Muon](https://arxiv.org/abs/2604.15297) (2026) beats AdamW, which trains our networks, for networks like ours in kind. It only needs trainings. The mean of the weights along a training, which that paper also recommends, is what our trainer keeps already.

**Idea 2, measured before any game and set aside** (one file of v057's training games, 1,241 searches whose three starts were all played): the mean error of a search's three games has a variance of 0.053, and chance alone gives 0.046. What lasts is 0.007 [0.002, 0.011], some 8 points of win chance, against 0.121 for one game. Three games say an eighth of a position's true error, so the worst tenth chosen that way would hold about 1.3 times the lasting error of starts drawn at random; the paper's games are short and have far less chance. Finding the misjudged positions for good would take many more games each than it would save. The error that the three starts of a search share is only a part of the whole: E226 measured the true chances at 0.09 to 0.11 of loss below the scores, and the positions played out below say the same.

**Already here in another form:** a beam over our whole turn, then the opponent's answer, then a value network ([Legends of Code and Magic](https://arxiv.org/abs/2609.06816), 2026: 26.8% of games won without search, 51.4% with); the smaller of two networks' values, against too much hope ([2026](https://arxiv.org/abs/2601.21306)), close to the doubts where networks disagree (no gain); weak plans left early in the short games; cells added up by zone, which brings Rapfi's small network 70 to 80 Elo: our correction knows where each cell is, and its sums for our half of the map apart from the other's took nothing off its loss (E226).

**A warning shared:** in a chess program trained in 2.5 days ([2026](https://arxiv.org/abs/2609.37447)), a network chosen for its lower loss was some 270 Elo weaker. Games decide here too.

**Bitwise:** filling a whole row of connected land with one addition would shorten the floods that follow a cut. `carry_out`, which holds them beside other work, takes 4.8% of the instructions at the tries of a real turn (12 positions, 3,200 tries; a first profile, with 200 tries, said 1.5%). A third less of it would be worth about 1 Elo, so it is not tried. At that depth the bot with both kinds of new inputs runs 6% more instructions than the one before.

## What our losses to older releases say

The owner's question (2027-01-01): can we learn from our weaker bots by playing them? [A first study](../research/2026-12-03-losses-to-older-releases.md), of v038, found that it lost to replies its search did not model. Here are the 32,000 games that judged v057 (`final`) and v056 over v055 and v054 (runs 53097353715 and 53098527881), each map played from both sides.

| Two losses compared | Correlation, over v055 | Over v054 |
|---|---|---|
| v057 and v056, same map, same side | +0.126 [+0.104, +0.148] | +0.116 [+0.094, +0.139] |
| v057 and v056, same map, other side | -0.070 [-0.090, -0.047] | -0.049 [-0.070, -0.029] |
| v057 with itself, the map's two sides | -0.072 [-0.101, -0.041] | -0.080 [-0.110, -0.052] |

A loss has two causes that come from the map: the side it favours, which the other side gains, and a kind of map that our bots play badly, which both sides lose. Half the sum and half the difference of the first two rows tell them apart: **some 9% of the spread of results is the favoured side, 3% a kind of map, and the rest, 88%, happens in the game.** So no opening and no kind of map explains our losses to weaker bots.

Games of v057 against older releases, on the session's machine, to read its losses turn by turn (v057 lost 2 of them to time, against v045):

| Against | Pairs | Lost by v057 | Elo |
|---|---|---|---|
| v053 | 300 | 115 of 600 | +250.0 [+217.0, +287.4] |
| v050 | 500 | 65 of 1,000 | +463.2 [+424.3, +511.5] |
| v045 | 700 | 82 of 1,400 | +482.4 [+445.2, +528.5] |
| v038 | 700 | 6 of 1,400 | +946.4 [+844.1, +1,223.8] |

**What the losses are not.** v057's own search (4,000 tries) judged every turn of its 262 losses to v053, v050 and v045, and of 100 wins against each, its scores turned into win chances by the turn:

| In the losses to | v053 | v050 | v045 | In the wins |
|---|---|---|---|---|
| Real reply worse than every reply modelled, by 15 points or more | 1.8% of turns | 1.5% | 0.8% | 0.1 to 0.2% |
| The next search finds the position worse by 15 points or more | 11.5% | 10.5% | 12.9% | 2.5 to 3.1% |
| The older bot's answer better than ours in its place, by 5 points or more | 1.5% | 0.6% | 0.4% | 0.3 to 0.9% |

v038 lost to replies that its search did not model (the first study). v057 foresees them: of the chance lost from the last turn at 50% or more on, they take a tenth (v045) to a quarter (v053). The rest goes when its next search, one turn further, finds less than the networks had said. And the older bots play no plan that it would not have found.

**The turning points, played out.** Each of the 183 turning points, and for each a position of a won game with the same score, was played 32 times by v057 against itself (600 tries a turn).

| Losses to | Losses, said | Losses, played out | Like positions, played out | Gap, in points |
|---|---|---|---|---|
| all | 66.7% | 61.4% [56.9, 66.1] | 70.2% [66.4, 74.0] | -8.8 [-13.7, -3.8] |
| v053 | | 49.6% | 67.1% | -17.5 [-25.9, -8.8] |
| v050 | | 66.4% | 72.5% | -6.2 [-16.4, +4.2] |
| v045 | | 73.6% | 72.9% | +0.7 [-5.9, +7.4] |

The losses to v053 come largely from positions that the search took for good and that were not. Those to v045 do not: these positions were as good as said, and the games were lost afterwards.

**How much is left to learn.** 400 positions drawn at random from turns 2 to 20, 32 games each: the loss of v057's scores is 0.392, and 0.301 for who knew the true chance, so 0.091 [0.076, 0.106] to gain. It is largest at turns 2 to 6 (0.711 against 0.544), where the scores say next to nothing though the true chances spread by 25 points; at turns 13 to 20 it is 0.034. Searching 4 or 16 times longer judges these positions no better.

## The first turns

The owner, 2027-01-01: the evaluation swings a lot in the first turns, even against weaker bots.

**The studio's bar goes back and forth by a fixed amount.** It is what the networks and the formula say of a position, without a search. Over 3,000 games of v057 against v053, v050 and v045, up to turn 7 they give the side to act 40 to 45% on average when it is the first seat and 46 to 50% when it is the second. Seen from one side, this turns over at each player's turn: 8.2 points a turn in turns 1 to 3 and 7.7 in turns 4 to 6, back and forth 97% of the time. With the mean of each turn taken out: 1.9 and 1.8 points. A search compares positions of the same turn and side, so the bot's choices hardly feel it.

**Without this, the scores say next to nothing before turn 7.** On the 124 positions of turns 2 to 6 played out 32 times, the true chances spread by 25 points; the bar's correlation with them is 0.32, the search's 0.3 to 0.4. At turns 7 to 9: 0.77 and 0.86.

**A start's chances are as spread, and do not last.** The first position of 60 maps, 32 games each by v057 against itself (600 tries a turn): the first seat wins 55.9% [48.7, 62.7], but from 0 to 32 games of 32 by the map, a spread of 26.3 points [21.8, 30.3] once chance is taken out. The bar at the first turn does not see it (correlation 0.12), nor do simple facts of the map: the distance between the HQs, its cells, mine spots and widths, each between -0.35 and +0.21.

A first reading was that the map decides. It does not: the starts of 118 other maps were played out too, and compared with positions reached on them 1 to 6 turns later in v057's games against weaker releases.

| Two measures of the same map, chance taken out | Agreement |
| --- | --- |
| Its start, at 600 and at 1,500 tries a turn (40 maps) | 0.81 [0.67, 0.92] |
| Its start, at 600 and at 300 | 0.69 [0.46, 0.87] |
| Its start, and a position of turns 1 to 6 | 0.11 [-0.10, 0.32] |
| The same, turns 4 to 6 only | -0.02 |

Each seat taken alone gives the same (0.00 and 0.17), so this is no mix-up of the seats. At 1,500 tries the starts' chances spread more, 29.4 points.

So a start does have a side that players of this kind win with, and the more surely the longer they think; but a few moves of a weaker player, or the answers to them, undo it. **The first turns matter much, and the scores hardly see it.** It is what E226 found between the plans of a turn: two that end within 2 cells of each other differ by 23.5 points, and the scores tell a quarter of it.

**The networks do learn from early positions, but of another kind.** In one file of v057's training games (1,028,641 positions), the chances said at turns 2 to 6 spread by 27 to 31 points; in its games against other releases, by 4 to 9. The training starts from positions that a search asked about, bad plans included. Half of its early positions are close ones (35 to 65%), and on these the loss is 0.684 at turns 4 to 6, hardly under the 0.693 of who says 50% each time. E224 trained networks on for the first turns: they told results better and played 15 Elo worse.

**The new networks are better on positions that no training saw.** The 400 positions played out 32 times, scored without a search by v057 and by the new bot (999978d60, a small network with boards of its own):

| Turns | Positions | Loss of v057's | New bot's, the difference |
| --- | --- | --- | --- |
| 1 to 6 | 124 | 0.687 | -0.0042 [-0.0079, -0.0009] |
| 7 to 9 | 65 | 0.537 | -0.0061 [-0.0135, +0.0016] |
| 10 to 12 | 76 | 0.357 | -0.0113 [-0.0192, -0.0034] |
| 13 to 20 | 135 | 0.139 | -0.0083 [-0.0171, 0.0000] |
| All | 400 | 0.415 | -0.0072 [-0.0108, -0.0037] |

**Under way:** two trainings on the new games (run 53175770493), one of which gives each cell 14 facts of its map (walks to either HQ and to a mine spot, detours, widths) through a small layer. They never change in a game, so they would cost the bot no time. With 1,000 steps on one file in the session, they take 0.0002 off the loss, 0.0003 to 0.0004 in the first turns, with both seeds.

**The facts of the map add little** (run 53189734339, 12,000 steps each, the same but for them):

| Large network | Loss | Turns 1 to 6 | Entropy, calibration, noise at the end |
|---|---|---|---|
| Without | 0.4401 | 0.4677 | 0.4446, 0.50%, 78% |
| With | 0.4396 | 0.4677 | 0.4443, 0.44%, 78% |

Nothing in the first turns, which they were for, and 2,000 characters or more in the bot: set aside.

## Play hard positions when behind, easy ones when ahead

The owner (2027-01-01), from how people play: "play positions that are harder to play for both players when losing, and easier to play for both when winning", and "maybe instead of just a score we could have a notion of uncertainty?" People judge a position by what they hold, and correct for how easily it turns. The bot's score is a chance of winning learnt from games that were played, with the players' mistakes in them: if it is right for calm and for sharp positions alike, the correction is already inside.

**It is.** 1,028,641 positions of 38,000 play-outs (run 53062664103, part 34), the networks of `-stack-all`. A small model foresees how much the chance will swing by the same side's next turn (correlation with the real swing 0.49, on other games). The networks' scores are turned into chances with a scale and a constant fitted for each turn on these same positions: with one scale for all turns, the early ones are priced too flat (last paragraph). By third of the swing foreseen within a turn, or within a row for those ahead or behind, on the half of the games that the small model did not learn from:

| Position | Calm: said, won | Middle | Sharp |
|---|---|---|---|
| Behind (chance under 27%) | 16.8%, 16.7% | 11.2%, 11.8% | 2.8%, 2.8% |
| Level | 50.1%, 49.4% | 49.4%, 49.3% | 50.1%, 50.8% |
| Ahead (over 73%) | 84.0%, 83.6% | 88.5%, 88.3% | 97.1%, 97.4% |

The same holds by the gap between the two networks, the units on the board, the free land, the gold, the income and the land that both can take: in each third, the log odds are off by 4% at most.

**Nor does the search favour uncertain positions.** Play-outs begin at positions that a search asked the networks about, after a plan and a reply. There the side to act wins 2.2 ± 0.4 points more than they say: a reply picked for its harm looks a little worse than it is. The gap is 2.8 ± 0.7 where the two networks agree most and 1.7 ± 0.5 where they agree least, so a plan gains nothing by being doubtful. One thing does tell: where the search's own score is close to the networks' the log odds are 17% too large, where it is far from them 21% too small, since a search that sees more than they do is mostly right.

**But a score is not worth the same all game long.** The points of a search's score that multiply the odds by e: 31 at turns 2 to 4, 44 to 50 at turns 6 to 9, 61 to 75 from turn 11 on. The short games turn scores into chances at 50 points, always. Study 4489 (branch `claude/ice-and-fire-e229-risk`) tries three things in games: that scale by the turn; near ties broken by hope (the mean of all replies) more widely when behind than when ahead, and the reverse; a share of the plan's chance taken from the mean of the replies rather than the worst, as if the opponent missed it once in ten or in four.

**No setting gains** (seeds 4489 and 4490, runs 53178273796 and 53192265563, the second stopped at 16 parts of 36; 81,980 games):

| Setting | Elo |
|---|---|
| Scale by the turn | -1.1 ± 3.4 |
| Near ties by hope: as wide as the turn says; wider behind; wider ahead | -2.9, -3.5, -1.7, each ± 4.8 |
| A tenth, a quarter from the mean of the replies | +1.5, +1.9, each ± 4.1 |

**Dropped.** The bot's chances already hold what a sharp position costs each side.

## What the owner's game says in general: the formula counts twice

The owner (2027-01-01): "Could you try to learn something more general from this example then?" In that game Red spent 50 of its 59 gold at turn 12 and lost to a threat two turns away. Two guesses, both measured on `seen`.

**Does a purchase pay what the bot says?** In games of `seen` against itself (600 tries a turn), one training or building of the plan played is taken out at random and both versions are played on, 4 times each. 3,658 purchases: the chance of winning falls by 15.5 points without it, the bot says 15.0 (gap +0.5 ± 1.0). By turn: +3.8 ± 2.3 at turns 6 to 9, -2.9 ± 2.3 at turns 10 to 12; -3.9 ± 2.5 when over 20 gold behind. On average it does not overspend.

**Does it misjudge threats two turns away?** On 255,937 positions of one part of the training games, by what it costs each side to reach the other's HQ: within 3 points everywhere, and knowing both costs takes 0.0007 off a loss of 0.4389. No.

**But what each side holds is priced wrong.** With a scale and a constant for each turn fitted on half of the starts, on the other half: at turns 11 to 14, when the other side ended its turn with under 10 gold the side to act wins 1.4 ± 0.4 points more than said, with 70 or more 3.7 ± 1.6 less. What both sides hold (land, units, buildings, gold, income), fitted on top of the score, takes off this much of the loss:

| Turns | The bot's score | The networks alone |
|---|---|---|
| 7 to 10 | 0.4452, -0.0027 | 0.4325, +0.0003 |
| 11 to 14 | 0.4240, -0.0077 | 0.4123, -0.0005 |
| From 15 | 0.4181, -0.0057 | 0.4077, +0.0001 |

**The networks price it right; the hand-made formula does not.** It is added to networks that learnt alone, so that land and units count twice, and gold, mines and towers too little. On 41,575 positions set aside, adding it takes the large network's loss from 0.4314 to 0.4465. It still earns its place in games, since it tells apart the plans of one turn, and every try at other weights for it lost (E227, E228).

**So the networks should learn with it beside them** (branch `claude/ice-and-fire-e229-formula`): during training the formula's points are added to the output before the loss, and the network learns what the formula leaves unsaid. What both know then counts once, and where the games say little the formula's order of the plans stays. Trial in this session, the small network, 1,500 steps on one part: with the formula its loss goes from 0.4527 to 0.4385 (0.4370 without the formula, before). Trainings on every game: both networks, with the formula at its usual share and at twice it.

**A test before the games says to expect little.** On the 26,460 plans of E226 (5,661 turns found again, each plan played out 4 or 8 times), of the differences between the plans of a turn, scored after the plan's worst reply:

| Score | Tells |
|---|---|
| Large network alone, with the formula as it plays | 13.7% ± 2.1, 14.2% ± 2.2 |
| Small network alone, with the formula as it plays | 12.1% ± 2.1, 12.4% ± 2.2 |
| Small network of the trial, trained beside the formula, with it | 11.7% ± 2.0 |
| The formula alone | 2.4% ± 0.9 |

The network may learn to take the formula back out, with what makes it useful. But this test hardly sees the formula at all (+0.5 ± 0.7), which games put at some 49 Elo: these plans are those that a search kept, and the formula may serve by throwing out the others (not checked). So the trainings get their games.

**More boards of its own for the small network** (48 in place of 16, run 53186176310): loss 0.4436 against 0.4445, for more time at each try. Not played.

**In games it loses** (run 53212969597, d1bb32047, 4,000 pairs over v057; both networks of run 53204248381 in `seen`'s code): **-3.4 [-10.8, +4.0]**, some 40 below `seen`. Beside the formula the large network's loss is 0.4316, as good as `seen`'s alone (0.4314), and the small one's 0.4378 (0.4370): the networks have learnt to take the formula back out. The bot then plays as one without it, which was put at 49 ± 15 below (E224). So what the formula brings is not knowledge that the networks lack, but the very error that it adds to their scores: it tells apart plans of one turn that they hold for equal. Dropped, with the trainings at twice the formula (one of the two was lost with its machine).

**The same networks in another place** (study 4491, run 53202902439, 135,604 games, branch `claude/ice-and-fire-e229-mix2`, commit a7665178c). The formula helps to find plans; does it help to judge the finished ones? Elo over `seen`, ± 3.2 (± 2.6 for the last):

| Setting | `seen` | Tried |
|---|---|---|
| Weight of the networks without the formula, asked at the plan's end, in the last choice | 0 | **50%: +7.5**, 120%: +6.1 |
| The same, asked at the end of the plan's short game | 0 | 50%: -3.9, 120%: -11.7 |
| The formula's share within the short games | 100% | 50%: -3.8, 0: -11.0 |
| The last of the five plans compared is the one that the networks alone prefer | no | **yes: +4.3** |

The two that gain, together: +11.5 ± 4.5. As a bot (c2680328, 99,971 characters, two loops of the search written once to make room; with both settings off it answers as `seen` in 8 games), 4,000 pairs over v057 (run 53213686606): **+47.7 [+40.4, +55.1]**, for `seen`'s +37.1 ± 5.2. It is the new base, *bare*.

**The correction trained beside the networks and the formula** (run 53204636422, 34,040 steps from the bot's own; branch `claude/ice-and-fire-e229-nearbot`) lowers the loss aside from 0.4327 to 0.4201, and plays level with the one before in `bare`'s code: +48.9 [+41.6, +56.1] over v057 (4,000 pairs, run 53215886563), for +47.7 [+40.4, +55.1]. Not kept: a better loss, no better bot, once more. It does not lose as the networks trained so did; the correction is small and only some of its inputs are the formula's, which may be why (not checked).

## Does the bot misjudge the games it plays itself?

The networks of `seen` were taught on games of older bots. 32,337 games of `seen` against itself (868,689 positions), then 40,010 of v057 on the same maps (1,072,003), 20 minutes each:

| Small, large network | Loss | Slope of the best scale | Calibration error |
|---|---|---|---|
| On `seen`'s games | 0.4257, 0.4188 | 1.15, 1.18 | 2.11%, 2.48% |
| On v057's, same maps | 0.4415, 0.4365 | 1.05, 1.06 | 0.82%, 0.93% |

A stronger bot turns the same lead into a win more often, so the scores are too close to even, which changes no order between plans. Nothing else is learnt from these games: 1,500 steps of training on them leave the small network at 0.4286 on other such games, and the same steps on v057's at 0.4256. So no generation of games by `seen` for its own sake.

## New ways to search: studies 4492 to 4497

Each study plays the bot against itself with every setting drawn at random for each side; Elo over the first value, 95% intervals. Stopped once they had answered.

**Who judges the finished plans** (study 4492, run 53217854832, 38,115 games, commit 42175c129). Nothing beats `bare`'s settings:

| Setting | `bare` | Tried |
|---|---|---|
| Weight of the networks' own opinion in the last choice | 50% | 0: -10.0 ± 7.0, 25%: -6.1 ± 7.0, 100%: -5.1 ± 6.9 |
| The same after the worst reply known | 0 | 40%: +1.0 ± 4.9 |
| Weight of the search's own score there | 75% | 40%: +2.0 ± 4.9 |
| Plans of the networks' choice among the five compared | 1 | 0: -6.1 ± 6.9, 2: -4.8 ± 7.0 |
| How far behind such a plan may be | 40 points | 80: +3.1 ± 4.9 |

**Other ways to find plans** (study 4493, run 53212558466, 75,594 games, commit 489c324c3):

| Idea | Result |
|---|---|
| An action put before the best plan, what no longer fits leaving it: the best of 20, of 60 such plans climbed on, one climb in 8 | +6.0, +4.4 (± 4.3) |
| One mend in three takes out all that the worst reply touches, all purchases, all moves | -0.2, +0.2, -6.7 (± 5.0) |
| Every other climb without the formula, with twice its share | -0.8, -2.3 (± 4.3) |
| A climb given up when 25, 60 points behind the best one at the same step | -0.6, -1.6 (± 4.3) |

The first lost 6 to 8 in E225 (study 8), on another bot; it is asked once more in study 4497.

**Climbs that see more than the worst reply** (study 4494, run 53215642158, 114,026 games, commit in `claude/ice-and-fire-e229-blend`). A plan's score is its value after the worst reply known. An action that helps against every other reply then brings nothing, and a climb leaves it. So a share of the score becomes the plan's value before any reply:

| Setting | `bare` | Tried |
|---|---|---|
| That share, in the climbs | 0 | 20%: **-10.1 ± 3.5**, 40%: **+7.2 ± 3.5** |
| The same in the scores that compare finished plans | 0 | 20%: +3.8, 40%: +4.6 (± 3.5) |
| That value by the networks without the formula | no | yes: -6.5 ± 2.9 |
| Only in every other pair of climbs | no | yes: +2.5 ± 2.9 |
| In the short games' searches too | no | yes: +0.5 ± 2.8 |

Both shares at 40%: +13.6 ± 6.4. That 20% loses where 40% gains holds in both halves of the games and in 5,700 others played here, and the draws are independent. The likely reason is its cost: the value before any reply is one more position to judge at each try. On the speed bank (600 tries, two rounds, on a busy machine), a share of 20% makes 7% fewer tries a millisecond (35.0 for 37.5), worth about 9 Elo at 87 a doubling, and 55% makes 4% fewer (36.0); the gain grows with the share, the cost does not.

**As bots** (the climbs alone at 40%, then the finished plans too; the large network in steps of 0.0027 to make room; branches `claude/ice-and-fire-e229-hope-climb` and `claude/ice-and-fire-e229-hope`), 4,000 pairs over v057 (run 53227771886): +46.1 [+38.8, +53.5] and **+52.0 [+44.6, +59.4]**, for `bare`'s +47.7 [+40.4, +55.1].

**A finer look** (study 4497, run 53226528995, 62,385 games, branch `claude/ice-and-fire-e229-curve`), over a share of 40% in the climbs and none in the last choice:

| Setting | Result |
|---|---|
| The share in the climbs: 0, 20, 30, 55, 70% | -6.2, -15.1, -11.3, +3.2, +1.1 (± 6.7) |
| The share in the last choice: 30% | +4.6 ± 3.8 |
| An action before the best plan: the best of 20, of 40 | +1.5, +6.0 (± 4.7) |
| 2, 4 hundredths less for the plan that the search put first | -10.6, -23.7 (± 4.7); 3 more: -23.5 ± 7.7 (15,666 games here) |
| The networks alone had the opponent passed, on the worst reply: 30% in the last choice | -3.6, +2.0 (± 3.9) |
| The opponent's second climb without the formula, with twice its share | -4.8, -3.2 (± 4.7) |
| The attacks without the formula | -0.6 ± 3.9 |
| A mend's command barred from all its steps | -6.9 ± 3.9 |
| Two climbs in 8 that go on from a middle step of the best plan without its next command | -3.4 ± 3.9 |
| The share in the short games' searches too | -6.6 ± 3.9 |

**Climbs without the replies, mends with them** (study 4498, runs 53230684803 and 53231414669, 104,393 games, branch `claude/ice-and-fire-e229-high`), over 55% in the climbs and in the mends, 30% in the last choice:

| Setting | Result |
|---|---|
| The share in the climbs: 0, 40, 70, 85, 100% | -16.7, -9.2, -2.2, -6.0, -1.9 (± 5.2) |
| The share in the mends and the beam: 0, 40% | +2.7, +7.8 (± 3.7) |
| The share in the last choice: 0, 50, 70% | +3.9, -8.2, -28.0 (± 4.2) |
| The short games' share of the turn: 24, 40% | -3.2, +2.2 (± 3.7) |
| A try dropped before the replies when they would have to help it by more than 0, 15, 40 points | -9.2, -3.9, +2.8 (± 4.2), for 20% more tries a millisecond |
| Plans up to 30 points behind have their replies searched, not 15 | +1.4 ± 3.0 |

**With 100% in the climbs, the replies count for nothing while a plan is made: -19.2 ± 7.3 when the mends disregard them too, +20.2 ± 10.0 when the mends give them 60%.** The climbs propose plans and the mends correct them. A climb against the worst reply known defends an unfinished plan, from a reply that the rest of the plan or of its gold would answer.

**As bots**, 4,000 pairs over v057 (run 53235406830): `blind` (3511dcfa6, climbs without the replies, 40% in the mends and the last choice, large network in steps of 0.0028) **+64.8 [+57.5, +72.2]**; `blindplain` (055c3d3db, the same without the tie break of E152 among the finished plans, steps of 0.0026, 99,360 characters) **+63.0 [+55.5, +70.5]**. `bare` had +47.7 [+40.4, +55.1]. **The base is now `blindplain`**, which has less code.

**The climbs are now out of ideas before the time ends.** They no longer depend on the replies, so that each first action gives one plan: on the speed bank, a climb takes 26 tries and a mend 45, and at a real turn's 2,000 tries most climbs are those forced to begin with an action that gains nothing; the best plan is a mend's in two turns of three, a forced climb's in one of eight. Study 4502 asks what to do with this time: mends of the next best plans, no forced climbs, actions put before the best plan.

**What to do with the time** (studies 4502 and 4503, runs 53236091685 and 53237637642, 50,848 and 58,779 games, branches `claude/ice-and-fire-e229-mends` and `-inner`), over climbs without the replies, 40% in the mends, 40% of the turn for the short games:

| Setting | Result |
|---|---|
| A mend's try dropped before the replies when they would have to help by more than 24 points | **+15.5 ± 4.0** |
| The short games' share of the turn: 32, 50% | +3.9 ± 4.0, -16.2 ± 4.3 |
| No forced climb; those only after all mends | -23.3, -3.9 (± 5.3) |
| The best three, eight plans mended in turn | -4.3, -6.9 (± 5.3) |
| Mends by beams of width 1, 3 | +8.7, -10.2 (± 5.2) |
| 20% in the mends | -8.3 ± 4.3 |
| Two climbs in three are mends | -3.6 ± 4.3 |
| One climb in 8 puts an action before the best plan | +0.8 ± 4.3 |
| Four climbs of the opponent against a plan, not two | **-13.5 ± 4.0** |
| 24 cuts offered at the first step, 8 at the later ones | +1.0, +1.1 (± 4.0) |
| A climb goes on with the share of the mends | -0.9 ± 4.0 |
| The short games' searches: climbs without the replies and mends by them alone; all as in the turn's own | +4.0, +1.8 (± 4.9) |

What makes a mend cheaper gains, and the forced climbs, which seemed a waste, are worth 23: other plans to begin from count more than more work on the best ones.

**As a bot**, `fast` (369090800, `blindplain` with the tries dropped before the replies, 99,491 characters): **+79.8 [+72.3, +87.4]** over v057, 4,000 pairs (run 53242333361).

**Over that bot** (study 4504, run 53240800253, 30,667 games, those played here included, branch `claude/ice-and-fire-e229-cheap-mends`):

| Setting | Result |
|---|---|
| The short games' searches: climbs without the replies and mends by them alone | **+14.9 ± 5.6** |
| One climb of the opponent against a plan, not two | **-49.9 ± 5.6** |
| 60% in the mends | +4.3 ± 5.5 |
| The short games' share of the turn: 28% | +3.6 ± 5.5 |
| Tries dropped from 12, 48 points | -1.9, +1.8 (± 6.8) |
| One climb in three is a mend | +0.8 ± 5.5 |
| Mends by beams of width 1 | -0.7 ± 5.5 |
| One climb in 5, in 14 attacks the best plan, not in 8 | -0.2, +2.4 (± 6.8) |
| No beam at the third climb | +1.1 ± 5.5 |

**As bots** (run 53243745681, 4,000 pairs each over v057): `deep`, whose short games' climbs disregard the replies too (aa90776bf, 99,332 characters), **+72.5 [+65.0, +80.1]**; `deepplain`, the same without the beam (e0f8a9e13, 98,426 characters), **+67.8 [+60.4, +75.3]**. Neither is above `fast`, where the study promised some 10. Two causes were looked for. *The opponent:* in the studies both sides search in the new way, and the inner searches, which play the opponent's turn, could foresee it better than v057's (the like was seen in E209). Study 4508 below says no: the inner searches gain against the older search as well. *The code:* `deep` no longer offers its climbs the towers on the cells where known replies enter, which the study's inner climbs had: the comparison with the study's code had been made with them off on both sides. With the towers back (`towers`, branch `claude/ice-and-fire-e229-deep-towers`, 9341c6332, 99,238 characters): **+83.8 [+76.3, +91.3] over v057** (run 53251677388, 4,000 pairs), against +72.5 [+65.0, +80.1] without them: today's base.

**More varied climbs** (study 4505, run 53243321196, 61,365 games, branch `claude/ice-and-fire-e229-rounds`):

| Setting | Result |
|---|---|
| A second round of climbs before the forced ones, with the formula 2.5 times, none | +2.0, +2.9 (± 4.8) |
| One climb in four with the formula 2.5 times, none | -1.3, -3.0 (± 4.8) |
| The last first action left out of the whole climb, not of its start alone | +0.6 ± 3.9 |
| The mends start at the seventh climb, not the third | **-11.0 ± 3.9** |
| Mends by beams of width 2, by plain climbs, over width 1 | +6.1, **-26.9** (± 4.8) |
| The short games' searches: climbs without the replies and mends by them alone | +14.0 ± 3.9 (against itself: see above) |
| One climb of the opponent against a plan, not two | **-53.4 ± 3.9** |
| No beam at the third climb | -0.5 ± 3.9 |

**Against itself and against the older search** (studies 4508 and 4509, runs 53246867090 and 53247923953, 84,099 games, those played here included, branch `claude/ice-and-fire-e229-rivals`). From here on, one side plays the older search in half of the games (`rival`: the answers of `bare` on 195 to 198 positions of 200; -36 ± 9 against `fast`). Over `fast`, in all the games, then in those against the older search:

| Setting | All | Against the older search |
|---|---|---|
| The short games' searches: climbs without the replies and mends by them alone | **+7.9 ± 4.7** | +12.2 ± 8.2 |
| The same for our own turn alone | +1.0 ± 4.7 | +3.7 ± 8.1 |
| Towers offered to the turn's climbs where known replies enter | +1.9 ± 3.8 | +4.3 ± 6.6 |
| Each gain weighed at random, by up to 30, 60% | -0.8, -2.4 (± 4.7) | -2.1, -2.4 (± 8.2) |
| Such climbs once no first action is left | +1.8 ± 3.9 | -0.2 ± 6.6 |
| Climbs near the best plan without the replies: one command out, from a middle step | +2.2, +0.4 (± 4.7) | +4.3, -0.6 (± 8.2) |
| The mends take out first the command missed least, most | +0.6, -6.9 (± 4.7) | -0.5, -12.3 (± 8.1) |
| The mends of a new best plan go on from the same place | +0.1 ± 3.9 | -2.8 ± 6.6 |
| No second climb of the opponent against a plan out of the running | -0.0 ± 3.8 | -1.5 ± 6.6 |
| Replies left unsearched 5 points behind, not 15 | **-8.7 ± 3.9** | -7.9 ± 6.6 |
| The same in the short games, 5, 0 points | +3.4, -2.9 (± 4.7) | +4.6, -7.6 (± 8.1) |
| A second round of climbs with the formula 2.5 times | -4.6 ± 3.8 | -13.3 ± 6.6 |
| 50% in the mends; 40% of the turn for the short games | +0.3, -3.5 (± 3.8) | +4.4, -6.1 (± 6.6) |
| Seven plans in the short games | -0.9 ± 3.9 | -3.1 ± 6.6 |
| The opponent's time there, 1, 1.8 times ours | -3.4, +2.3 (± 4.7) | -8.8, +2.5 (± 8.2) |
| The first search of a round 1.1 times the others; plans left 3, 12% behind; climbs to 45, 75% | +2.4; +0.2, +2.3; -2.0, -3.1 | -1.1; -2.0, +7.4; -4.5, -4.0 |

Only the inner searches gain. The other ways to vary or direct the climbs and the mends change nothing: the search is at its best on them.

**Which older rules are still needed** (study 4510, run 53251529097, 69,202 games, half of them against the older search, branch `claude/ice-and-fire-e229-ablation`), over `fast`:

| Setting | Result |
|---|---|
| 0.7, 1.41 times the time of a turn | **-54.9, +38.5** (± 5.2) |
| No formula, in our own climbs, anywhere | -4.7, **-42.6** (± 5.2) |
| 12, 32 replies in the memory, not 20 | **-11.9**, +2.7 (± 5.2) |
| Share of the value before any reply in the last choice, 30, 55%, not 40 | -2.0, **-12.4** (± 5.2) |
| The short games' searches without the replies | +4.3 ± 4.3 |
| No credit for the enemy units removed | -1.5 ± 4.3 |
| Moves inside our land and the like not put last after turn 6 | +3.3 ± 4.3 |
| None, four of the opponent's cuts among the replies, not two | +2.9, -2.0 (± 5.2) |
| Replies left out of a try from 15, 60 points above the worst, not 30 | -3.5, -2.1 (± 5.2) |
| The best plan attacked until it loses more than 0, 8 points, not 3 | +1.8, +1.9 (± 5.2) |
| Attacks of 1, 6 steps, not 3 | +4.9, +1.7 (± 5.2) |
| Climbs that leave out the actions that lost 40 points | +0.8 ± 4.3 |
| No whole search of the opponent's once out of ideas | -2.5 ± 4.3 |
| No mend against the short games' answers | -4.6 ± 4.3 |

Time is worth some 75 Elo a doubling upwards and 110 downwards, so a tenth more speed is worth 10 to 15. The credit for removed units, the order after turn 6 and the cuts among the replies are no longer needed.

**Where the tries go** (speed bank, 1,000 tries a turn): a climb ends with a check that tries again every action that did not gain last time. These checks take 52% of our climbs' tries and 49% of the opponent's. They find something in 32% and 39% of the cases, and then all starts over.

**Sparing these checks gains nothing** (studies 4511 and 4512, runs 53254215242 and 53256090091, 61,096 games, half of them against the older search, branch `claude/ice-and-fire-e229-shared-gains`), over `towers`:

| Setting | Climbs a millisecond | Result |
|---|---|---|
| One last check a climb, which takes each gain as it comes: in both sides' climbs, ours, the opponent's | +4%, -2%, +4% | **-7.2, -6.7**, -5.1 (± 6.4) |
| The climb goes on after it | | +0.1 ± 4.5 |
| The opponent's gains kept from one plan's replies to the next, which spares two thirds of its first step | +7% | -4.3 ± 4.5 |
| The same between the short games' searches | | +1.2 ± 4.5 |
| Last checks that leave out what lost 40, 20 points: ours | +1%, +3% | -3.9, -3.3 (± 5.5) |
| What lost 20, 10 points, not 40: the opponent's | +2%, +4% | -1.2, -5.0 (± 5.5) |

More climbs in the same time do not make up for climbs that end a little worse.

**What is tried and what is chosen** (speed bank, from turn 7 on): a level-1 training on free land two steps or more from the opponent's active land takes 20% of our tries and 21% of the opponent's, for 1.6% and 1.2% of the actions chosen; a tower three steps or more away, 5% and 2%, for 0.6% and 0.3%. Studies 4513 and 4515 leave them out.

**Leaving them out of our climbs loses** (studies 4513 and 4515, runs 53256880951 and 53258423386, both stopped once answered, branches `claude/ice-and-fire-e229-spare` and `-harvest`, 60,520 games, 8,589 of them on the session's machine, half against the older search), over `towers`:

| Setting | All games | Against the older search |
|---|---|---|
| The trainings left out: of the opponent's climbs | +0.8 ± 6.4 | +6.3 ± 11.2 |
| of all climbs and mends | **-13.6 ± 6.4** | -9.5 ± 11.1 |
| and the towers three steps or more away | **-16.8 ± 6.4** | -16.5 ± 11.2 |
| Before one of our steps is settled, the actions that would win it by gaining 5, 15 points more than last time are tried again | +3.7, -0.0 (± 5.6) | +1.3, -3.8 (± 9.7) |
| The same for the opponent's steps | +2.0, +0.0 (± 5.6) | +8.8, +6.9 (± 9.7) |
| The opponent's last checks leave out what lost 80 points, nothing, not 40 | -1.4, -2.7 (± 5.6) | -8.7, -6.6 (± 9.7) |
| Climbs that follow the 2, 3 best partial plans, each end a plan (4515 alone, half the games) | +0.7, -3.0 (± 6.9) | +5.1, +2.4 (± 11.2) |

An action chosen once in sixty is worth its tries. Nothing else here gains; single changes to the climbs now bring less than these games can show, so study 4516 varies 29 settings of the new search at once, each at its value in half of the games.

**`lean`** (8ddfbadaf, branch `claude/ice-and-fire-e229-lean`): `towers` without the beam, the order of its own after turn 6 and the credit for removed units. **+81.1 [+73.5, +88.7]** over v057 (4,000 pairs, run 53261250886), level with `towers`, and 1,709 characters shorter.

**29 settings at once** (studies 4516 and 4517, runs 53260916183 and 53262354337, branch `claude/ice-and-fire-e229-many`, 251,706 games, half of them against the older search), over `towers`. What may gain:

| Setting | All games | Against the older search |
|---|---|---|
| A finished plan's value before any reply counts 33% of its score, not 40% | +4.5 ± 2.2 | +6.7 ± 3.9 |
| No separate word of the networks alone in the last choice | +3.8 ± 2.2 | +4.3 ± 3.9 |
| The correction counts 1.25 times as much, 0.8 times | +3.2, **-8.8** (± 2.7) | +4.2, -8.4 (± 4.7) |
| No ready-made cuts among the opponent's replies to a plan | +4.3 ± 2.2 | +0.7 ± 3.9 |

What loses: the formula at 100% until turn 8 (-9.6 ± 2.7), at 35% after it (-9.2 ± 2.7), climbs begun later in the short games' searches (-3.9 ± 2.2), plans kept there from twice as far behind (-3.0 ± 2.2). The others are within 3 points of no change: time of the short games, plans compared, replies kept, attacks, steps, weights of the two networks.

With 35 values tried, the best ones are partly luck. The first three gain against both opponents and go together into **`tuned`** (b0757c091, branch `claude/ice-and-fire-e229-tuned`, over `lean`); the fourth does not gain against the older search and is left out.

What `lean` leaves out may be worth a little: the beam +1.2, the credit for removed units +1.7, the order after turn 6 +2.1 (± 2.2 each), +5.0 ± 3.8 together. So the three settings also go into **`full`** (4c8de3c72, branch `claude/ice-and-fire-e229-full`), which is `towers` with them, at 99,289 characters.

| Bot, over v057 (4,000 pairs) | Elo | Timeouts, its own and v057's | Run |
|---|---|---|---|
| `tuned` | **+87.3 [+79.7, +94.9]** | 31, 30 | 53271343913 |
| `full` | **+88.0 [+80.5, +95.5]** | 66, 31 | 53272445705 |

They are level. One of `full`'s nine machines made 36 of the 97 timeouts (23 and 13); on the eight others it still has 43 for 18. The three settings do not change how a turn is timed, `towers` without them had 33 for 41, and `tuned` with them has as many as v057, so this may be chance; not settled.

With them, `a_short_game_takes_the_better_answer_found_in_another` fails on both bots: its one map no longer shows a changed answer and a lowered score (below).

**Two actions that gain only together** (branch `claude/ice-and-fire-e229-duo`). A climb adds one action at a time, so it stops where no single one gains. At the end of the best plan, the 12 actions that lose least (60 points at most) are each followed by a second one, near what the first changed or possible only after it. On the speed bank this improves the best plan in 61 of 361 cases, by 7 to 9 points at the median, for as many climbs as before. **`couple`** (branch `claude/ice-and-fire-e229-couple`) is `tuned` with it, at 98,749 characters.

**Studies 4518 and 4519** (runs 53271824240 and 53273603176, both stopped once answered, 151,444 games, 14,381 of them on the session's machine, half against the older search), over `full`:

| Setting | All games | Against the older search |
|---|---|---|
| Two actions more, scored without the replies, with them | +2.8, +2.3 (± 3.5) | +1.8, +3.7 (± 6.1) |
| No ready-made cuts among the opponent's replies | +5.0 ± 2.9 | +5.7 ± 5.0 |
| The mends' tries count the plan's own value for 50%, not 40% | +3.2 ± 2.9 | +4.6 ± 5.0 |
| A finished plan's own value counts 27%, not 33% | +0.7 ± 2.9 | +1.8 ± 5.0 |
| The correction counts 1.5 times as much, not 1.25 | -2.0 ± 2.9 | -3.4 ± 5.0 |
| A plan leaves the short games 4 hundredths of a win behind, not 6 | -2.6 ± 2.9 | +1.2 ± 5.0 |
| Climbs of the short games' searches begun until 50% of their time, not 60% | +1.3 ± 2.9 | +3.0 ± 5.0 |

The pairs of actions are positive in every reading and established in none, so `tuned` goes to the judgement without them. The mends' 50% gave +1.4 ± 2.2 in studies 4516 and 4517 and -1.0 ± 3.9 against the older search: left as it is.

**Study 4520, stopped early** (run 53278256898, branch `claude/ice-and-fire-e229-exchange`, 26,156 games): the owner, 2027-01-02, "once the bot is submitted we can look for its ranking and stop working on it". After one command is taken out, two in its place: -4.3; the opponent's worst reply given two actions more: +4.1; the second best plan given them too: +5.7; no pairs at all: -2.9 (± 6.9 each). Nothing is settled.

**Without the ready-made cuts among the opponent's replies** (two a plan), `the_replies_left_out_seldom_change_the_worst` fails: it wants a quarter of the known replies left out, and the score within 10 points in 97% of the cases. The cuts are the replies left out most easily: 32.8% left out with them, 23.2% without. Fewer points of margin leave out more but miss the limit of 97%; a second margin, beyond which even a reply near the action is left out, misses one or both at each of seven settings. The cuts stay.

## The SPRT: rejected on late answers, then accepted

**Second run, accepted** (53282044990, at 954fd21d, the same release file and maps, on the owner's word: "Run the SPRT once again please"): **+81.1 [+52.2, +111.1]** after 240 pairs (LLR 3.69). v058 lost 4 games on time, as many as are allowed, and v057 4.

Over both runs, v058 was late in 12 of 960 games and v057 in 9, about three times as often as in the judgement for both. These machines stalled more that morning; why is not known.

**First run, rejected.** Run 53281176462, on #562 at 231b1cb5, 4 runners: stronger, **+78.0 [+46.8, +110.5]** after 240 pairs (LLR 3.02 for a bound of 2.94), and **rejected**: v058 lost 8 of 480 games on time, where 4 are allowed (1%, ADR 0015). v057 lost 5 in the same games.

What the blocks' files say:
- **Both bots, in bursts.** 8 of the 13 late answers fall in 2 of the 12 blocks, on two machines: 2 of each bot in one, 3 of v058 and 1 of v057 in the other. There, both games of pair 64 ended one after the other, each on a late answer of another bot.
- **Neither bot answers later than the other.** The longest answer of a game, first turn left out: a median of 35.6, 45.3 and 36.1 ms on the three machines for v058, 35.4, 45.3 and 36.0 for v057, for limits of 38.6, 49.1 and 39.2.
- **In the judgement,** the same file was late in 63 of 16,000 games (0.39%), v057 in 53. At that rate, 480 games hold 1.9, and 5 or more come 4 times in 100 if late answers are independent, which bursts are not.

So the machines' stalls are the likely cause, as in the two first runs of v037 (ADR 0064); no trace of a stall was recorded, so it is not proven.

## Test games on CodinGame: the machines froze that morning

2027-01-02, from 10:08 UTC, each bot against itself. Until 11:18, **v058 lost 9 of 76 games to a late answer and v057 4 of 31,** the last 40 played in turn (2 of 20 and 3 of 20). Five more sets of v058, each ended at its second freeze (11:47 to 13:51), lost 2 of 9, 2 of 15, 2 of 20, 2 of 4 and 2 of 9. In all, 19 of its 133 games were lost to a late answer, and 23 held a freeze.

Two of our bots play each of these games, so about one side in 14 was late. In the ranking games since 2026-12-24 our side was late about once in 80, and v057 in none of 40 sides the day before.

**Submitted all the same** at 13:56 UTC (submission 42177572), on the owner's word: no set had passed their rule (fewer than two freezes in about 20 games), and nothing showed the machines calming down. At that rate a set passes by luck about once in eight, so waiting for one proved little.

**The ranking: 1st of 114, with 8 of its 160 games lost to a late answer,** 5.0% [2.6, 9.6]. Our submissions since 2026-12-24 had lost 19 of 1,451 that way, 1.3% [0.8, 2.0], v057 1 of 160, and the worst before, v035, 7 of 160. In that morning's test games v057 had been late in 4 of 62 sides, 6.5% [2.5, 15.4], and v058 in 9 of 152 of its four full sets, 5.9% [3.1, 10.9]: the machines are the likely cause. A smaller weakness of v058's own is not excluded, since v057's sample is small and v058's opponents were late once in 160 games, as usual.

Without the late games, v058 won 131 of 152 (86%) and v057 138 of 159 (87%): a ranking is too small to show the gain of the judgement, or to contradict it.

**Not a fault of the bot, as far as the replays show:**
- Both bots are late as often. The first three late turns of v058, rebuilt from the games' logs and played 25 times each here with the release's code: 33 to 57 ms, and at most 0.7 ms between two readings of the clock.
- In 1,772 turns of local games, 5.8 ms at most between two readings, and 6.0 for v057 in 1,754.
- The one late turn that printed its line had done its usual work (2,616 tries), and ended at 84.6 ms for 57. The other two printed nothing.

## Three tests that the new networks fail

**Changed on the owner's word** (2027-01-02: "Ok for these tests"), as proposed to him, in the release's pull request. What they showed, and how they read now:

| Test | Now |
|---|---|
| `a_short_game_takes_the_better_answer_found_in_another` | 24 maps in place of one, the same conditions |
| `units_that_say_the_same_are_kept_once` | the pairs that never change on the positions are counted, and they and the copy alone are left out; the same limit of 0.01 points. On 1,600 positions, not 200: on 200, a pair that changes on a few of them costs less to leave out than the copy does, by the little that the least squares add to every input |
| `a_packed_network_gives_the_training_s_output` | looser: 0.0005 of the output's mean square for 0.0001, and 0.15 points for 0.1 |

The second holds for the test's own network. Of three others tried, one still leaves out such a pair before the copy (0.005 points off); every one stays under the limit.

- `a_short_game_takes_the_better_answer_found_in_another` wants an answer changed and a score lowered among the 4 positions of one map. Over 24 maps (96 positions), the bot with the new networks changes 54 answers and lowers 22 scores, the bot before 61 and 19, and every other check of the test holds on all of them. One map shows both on 12 of the 24 (13 before), so the test passes or fails by the map's luck.
- `a_packed_network_gives_the_training_s_output` compares a random network once packed with the trainer's: 0.03 to 0.11 points apart over 6 networks of each of 4 shapes, for a limit that one of them exceeds. It was rounding: with the finer steps above, it passes.

On the bot of 999978d60, whose sums take the finer steps, all 152 tests pass unchanged; the first one still depends on its map. The trainer has one of its own that fails since the 83 bitboards, `units_that_say_the_same_are_kept_once`: a random network of 32 pairs, cut to 22, must lose less than 0.01 points. The pruning is sound: where the pairs dropped say nothing new, nothing is lost (0.0000 on 6 networks with 1 or 2 dropped). But the test drops 10 of 32 and expects 9 of them to be silent, which 51 bitboards gave by luck and 83 do not.

On `bare` (the sums of before, which play better), `a_packed_network_gives_the_training_s_output` fails again: the part of the output lost to rounding is 0.00028 for a limit of 0.0001 (0.00006 on v057, whose cells hold fewer bitboards), and one network in 12 is 0.118 points off for a limit of 0.1. A cell's weights are rounded bitboard by bitboard, then added. Rounding them once added halves the error, to 0.00013, and no more; the plain way of writing it, half always upwards, doubles it instead, since the same small drift is added for each of the 144 cells. Left as it is: a twentieth of a point changes no decision, and the code is at its size limit.
