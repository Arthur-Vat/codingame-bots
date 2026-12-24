# 0073. A campaign is judged by one fixed-size run, played in shared blocks

- Status: accepted (owner, 2026-12-23); decision 5 superseded by [0076](0076-experiments-leave-machines-free.md)
- Date: 2026-12-23
- Supersedes: [0049](0049-parallel-evaluations-and-nightly-league.md) decision 2, for how a screening's pairs are split between runners
- Scope: framework

## Context

A campaign is a series of experiments stacked toward one goal, such as +40 Elo over the release it starts from. The campaign that gave `ice-and-fire-v046` was followed by the SPRTs of its successive candidates: +25.0, +15.0, +33.4 and +52.5 Elo, while the fixed-size screenings of the last one read about +38 ([E199](../../games/ice-and-fire/journal/E199-stack.md)). An SPRT stops as soon as it is confident, so its estimate leans high and rests on few games. It answers whether a candidate is stronger, not by how much: over 8,000 pairs, the release of that last SPRT (+52.5) is +39.0 above the one before (below).

A gain can also depend on the opponent. A change that led the bot it was built on by about +20 twice gained nothing against the release before it ([E209](../../games/ice-and-fire/journal/E209-transfer.md)).

On 2026-12-23 the owner agreed to judge a campaign on a run of a fixed size, "on a lot of games to be sure", with varied maps and seeds, and without games against zasmu: "I want it to be fully on the CI". The size chosen was 8,000 pairs, with games against older releases reported but not judged. The owner then asked to use the runners better first: "can't we optimize runners more before that?", "Don't some runners finish earlier? Could we make sure the usage is maximized?"

What was measured that day, with `ice-and-fire-v046` against `ice-and-fire-v045`:

- **Inside a runner, nothing is lost:** four games at once keep its processors 97 to 99% busy.
- **Between runners, a lot is.** Each played the same number of pairs, at speeds that differ by a factor of two: over the shards of three screenings, runners stood idle 4, 18 and 30% of the time. Each also compiled the same programs for about 2 minutes.
- **GitHub's ARM machines play more.** Their 4 processors are whole cores, where the others are 2 cores shared in two. Three of them played 81, 81 and 97 pairs a minute, three ordinary ones 37, 44 and 59.
- **Whether they judge alike is open.** The bot gave the same answers on the 200 positions of the speed bank, at a fixed number of tries. Its search ran 2.10 to 2.42 tries for each unit of the calibration's workload on ARM machines, 2.02 to 2.33 on ordinary ones. Over a whole match of 8,000 pairs on the same maps, ARM machines gave +43.0 Elo [+38.3, +47.6] and ordinary ones +39.0 [+34.4, +43.7] (runs 51447474897 and 51449609147). Compared pair by pair, ARM gave 3.9 more, [+0.1, +7.8]: at the edge of what chance alone gives. A bias is neither shown nor excluded, and it could be as large as the precision of a campaign's result.
- **Shared blocks work.** With this record's rule for the blocks, 16 ordinary runners, the fastest twice as fast as the slowest, ended within 20 seconds of each other and stood idle 1.1% of the time. The whole run took 11 and a half minutes, against 9 and a half on ARM machines (with an earlier rule for the blocks).

## Decision

1. **A campaign is judged by one run of 8,000 pairs, of its final bot against the release it started from.** It is played on GitHub, on maps drawn for that run (0066), once, when the campaign ends. Its Elo with the 95% interval, about ±4.7, is compared with the campaign's goal; when the interval holds the goal, the owner decides. The SPRT stays the gate for merging a release, and its estimate is not a campaign's result.
2. **Games against older releases are reported with it, and judge nothing.** The final bot and the release the campaign started from each play 4,000 pairs, on the same maps, against each of the two releases before that one. The report says whether the gain shows there too. If it does not, the owner decides what follows.
3. **A fixed-size run, a screening included, shares its pairs between runners in blocks.** The pairs are numbered, and a pair's games depend on its number and the run's seed only. They are cut in advance into blocks of consecutive pairs, large ones first and small ones at the end. A runner claims the next block when it is about to run out of games, so a fast runner plays more and all of them end together. Every pair counts once, whoever played it and whenever it finished: which runner is fast has no effect on the result. When two runners claim a block at the same moment and both play it, the copy of the runner with the lower number counts, a choice that does not look at the results.
4. **The programs of a run are compiled once,** on a machine of the kind that plays, and handed to its runners. Each runner still calibrates itself ([0048](0048-ice-and-fire-codingame-speed.md)).
5. **A run uses at most 16 runners,** so that the other workflows keep some of the account's concurrent jobs.
6. **Fixed-size runs play on GitHub's ordinary machines, as the SPRT does.** ARM ones can be asked for by hand, for a first look. They may judge a game once matches on the same maps, compared pair by pair, put the whole 95% interval of the difference between the two kinds within 5 Elo of zero, about a campaign's precision.

## Consequences

- A campaign's gain is known with the same precision whatever its size, and the four numbers of four SPRTs give way to one.
- A run of 8,000 pairs of A Code of Ice and Fire takes about 12 minutes, compiling included, and one of 8 variants at 1,200 pairs a little more. The same seed gives other games than before this record, since seeds came from the shard and now come from the pair.
- A runner that fails loses the pairs it had claimed. The report says how many are missing, and the run is started again.
- A block played twice costs a little: 224 of the 8,000 pairs of the ordinary run. Claims are artifacts of the workflow run, kept one day: a run leaves a few hundred of them at most. An artifact's name is no lock, since GitHub accepted two of the same name within a second: hence the rule for a block played twice.
- The SPRT and the league still give each runner its own games, on ordinary machines. The SPRT's rounds wait for its slowest runner, so it is the next to gain from shared blocks, in a change of its own, since it decides what is merged.
