# Where the next gains could come from (2026-12-24)

The owner asked for a look at the next directions by reasoning alone, without new experiments. Everything below comes from games already played and from the journal, up to `ice-and-fire-v049`. Expected gains are guesses unless a source is given.

## Where v049 loses

- **Against two players.** In its 160 ranking games (submission 42094365) it won 99 of 110 against the others, and 26 of 50 against zasmu and Yizhi1026.
- **Between turns 7 and 12.** Those 50 games are level at turn 6 and mostly decided by turn 12 ([E221](../journal/E221-time-left-over.md)).
- **Before its score can tell.** The score of a won game is above that of a lost one 70% of the time at turn 7, 85% at turn 9 (17 won and 17 lost games compared: rough figures).

## Worth trying, in this order

1. **Look 2 or 3 turns further at turns 4 to 8.** The largest headroom measured: +92.5 [+61.6, +124.8] and +161.9 [+127.4, +199.7] on v042, over 200 pairs, at about 300 and 1,200 ms a turn ([THEMES](../journal/THEMES.md), "Depth"). At turns 4 to 7 the main search ends after about 5 ms of 45, so some of it may fit now. **Tried since: no gain** ([E221](../journal/E221-time-left-over.md)): whole turns played out after the deep step's leaves lose 2.1 and 5.7 ± 3.4, within the 45 ms.
2. **Teach the network to compare two plans of the same turn.** It learns to say who is winning, and most of that is out of the turn's hands. What the search needs is which of two close plans is better. In December a perfect choice between the two best plans would have won 5.6 points of win rate more at each decision, while the score's choice led by 0.9 ([dynamic depth](codingame/2026-12-13-dynamic-depth.md), section 14; the hand-made evaluation, before the network). The way: play out both plans from the same position, and fit the difference. A check without games comes first: on positions kept aside, does it pick the better plan more often than v049's network? The ranking fit named in [E155](../journal/E155-teacher-fit.md) was never screened. **Tried since: no gain** ([E221](../journal/E221-time-left-over.md)): trained on pairs or on results, a network orders two plans as well.
3. **Choose the opening by playing it out.** Turn 1 uses about 660 of its 1,000 ms, on a plan that ignores the opponent; turns 2 and 3 use 0.1 of 50. Picking only the order of ties by a crude playout gave +12.9 [+3.3, +22.4] ([E133](../journal/E133-tie-pick.md)). Against it: the hard games are level at turn 6, at least in cells. **Settled otherwise** ([E221](../journal/E221-time-left-over.md)): the search plays from turn 1 and the planned opening is gone.
4. **Learn which commands are worth trying first,** to make the look-ahead of point 1 cheaper. Only if point 1 gains. Pruning is risky: never trying again what had lost took a variant from +34.6 to −42.3 Elo over v047 ([E219](../journal/E219-results-and-speed.md)).

## Ruled out by the numbers

- **A quick filter before the replies are checked.** Two thirds of the plans are refuted after 3.1 replies, the others need all 11.1 ([E215](../journal/E215-killer-first.md)). Even a perfect filter leaves 11.1 / 3 + 1 = 4.7 scores a plan instead of 5.6: 16% fewer, a few Elo at 45 a doubling.
- **Answering sooner to avoid timeouts.** Three of the 160 games were lost to a timeout, 0 to 7 in earlier releases. Answering 10% sooner costs about 7 Elo, for a gain of at most about 15 if it removed them all, which it would not.
- **A bigger network or more inputs.** The last eight fits differ by 0.0014 in their error on results (0.2583 to 0.2597), and the wider ones of E219 and E220 were no better.
- **More work on the opponent's replies, or gold kept in reserve.** The games with a badly missed reply were lost no more often (21% against 23%), and every reserve tried lost or was level. Their large final strikes, paid from 152 gold on average against our 8, come at turn 23, long after the games part.
