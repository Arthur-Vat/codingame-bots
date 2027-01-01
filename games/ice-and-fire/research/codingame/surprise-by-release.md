# The search's surprises, release by release

A check run on each release's CodinGame games (asked by the owner on 2026-11-14, after [2026-11-14-overconfidence.md](2026-11-14-overconfidence.md), whose sections 3 and 3d define the two measures): does a new release leave fewer positions in which the opponent's reply costs a lot?

Each row is the section "The release's check" of `ice-and-fire-review codingame-surprise` on the release's collected games (the branch `claude/codingame-games`; the steps are in the skill `deliver-release`), judged by the plan bot's search at 600 tries:

- a **large miss** is one of our plies whose real reply left 50 or more below the worst reply the search modeled (shares of the *normal* plies, those whose values hold no threat on an HQ);
- a **foreseen large removal** is a normal ply whose reply removed 10 or more of our cells while the search expected about that much (a surprise above −20): the price of a weak position built earlier;
- an **HQ threat not foreseen** is a ply after which the opponent can pay a chain to our HQ, or took it, when the search expected neither (share of all plies).

The opponents differ from one release to the next (a release's ranking games, then the collection's test games against the top players), and so does the share of games lost: read a row beside its *Lost* column.

| Release | Games | Lost | Plies | Normal plies | Large misses | Foreseen large removals | HQ threats not foreseen | Data | Judge |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| ice-and-fire-v023 | 306 | 51% | 4053 | 3514 | 63 (1.8%) | 102 (2.9%) | 19 (0.5%) | 0992ae7 | v026 (main at 6a22ae3) |
| ice-and-fire-v024 | 131 | 60% | 1877 | 1605 | 29 (1.8%) | 51 (3.2%) | 17 (0.9%) | 0992ae7 | v026 (main at 6a22ae3) |
| ice-and-fire-v025 | 157 | 47% | 2015 | 1760 | 41 (2.3%) | 64 (3.6%) | 13 (0.6%) | 0992ae7 | v026 (main at 6a22ae3) |
| ice-and-fire-v026 | 220 | 51% | 2992 | 2636 | 50 (1.9%) | 62 (2.4%) | 7 (0.2%) | 0992ae7 | v026 (main at 6a22ae3) |
| ice-and-fire-v028 | 158 | 38% | 2184 | 1982 | 48 (2.4%) | 66 (3.3%) | 16 (0.7%) | e3b20fa | v028 (its tag) |
| ice-and-fire-v036 | 80 | 82% | 1181 | 998 | 30 (3.0%) | 23 (2.3%) | 17 (1.4%) | 27a4175 | v036 (its tag) |
| ice-and-fire-v037 | 1076 | 81% | 16595 | 14015 | 318 (2.3%) | 386 (2.8%) | 195 (1.2%) | 2810c73 | v037 (its tag) |
| ice-and-fire-v038 | 195 | 87% | 3003 | 2502 | 50 (2.0%) | 64 (2.6%) | 43 (1.4%) | 2810c73 | v038 (its tag) |
| ice-and-fire-v039 | 208 | 41% | 2744 | 2475 | 59 (2.4%) | 46 (1.9%) | 31 (1.1%) | 6e735f9, with its ranking games | v039 (its tag) |
| ice-and-fire-v046 | 1724 | 67% | 27221 | 23252 | 510 (2.2%) | 605 (2.6%) | 303 (1.1%) | 7694940 | v046 (its tag) |
| ice-and-fire-v047 | 293 | 67% | 4994 | 4233 | 369 (8.7%) | 83 (2.0%) | 1 (0.0%) | 7694940 | v047 (its tag) |
| ice-and-fire-v048 | 158 | 29% | 1890 | 1746 | 93 (5.3%) | 40 (2.3%) | 3 (0.2%) | its ranking games | v048 (its tag) |
| ice-and-fire-v049 | 182 | 24% | 2165 | 1995 | 115 (5.8%) | 34 (1.7%) | 1 (0.0%) | its ranking games | v049 (its tag) |
| ice-and-fire-v050 | 159 | 18% | 1869 | 1749 | 132 (7.5%) | 29 (1.7%) | 4 (0.2%) | 7694940 | v050 (its tag) |
| ice-and-fire-v051 | 160 | 24% | 1961 | 1789 | 128 (7.2%) | 56 (3.1%) | 5 (0.3%) | 4d5c5ab | v051 (its tag) |
| ice-and-fire-v052 | 160 | 21% | 1920 | 1786 | 143 (8.0%) | 39 (2.2%) | 2 (0.1%) | its ranking games | v052 (its tag) |
| ice-and-fire-v053 | 158 | 20% | 1881 | 1754 | 120 (6.8%) | 63 (3.6%) | 4 (0.2%) | its ranking games | v053 (its tag) |
| ice-and-fire-v054 | 159 | 18% | 1856 | 1719 | 78 (4.5%) | 66 (3.8%) | 2 (0.1%) | 5f7530d | v054 (its tag) |
| ice-and-fire-v055 | 171 | 19% | 1993 | 1858 | 103 (5.5%) | 76 (4.1%) | 4 (0.2%) | 037cf9ad | E227's first build, which searches as v055 |
| ice-and-fire-v056 | 159 | 16% | 1786 | 1684 | 86 (5.1%) | 43 (2.6%) | 3 (0.2%) | c6198f6d | v056 (its tag) |
| ice-and-fire-v057 | 159 | 14% | 1737 | 1573 | 64 (4.1%) | 35 (2.2%) | 9 (0.5%) | 915eb9454 | v057 (its tag) |

*Games* are those with a judged ply (a game that ends before the middle game has none). *Data* is the commit of the data branch read; *Judge* the release whose search judged the plies: these four rows by main's build at 6a22ae3, whose search is v026's (the bot's mode `surprise` came after the tag `ice-and-fire-v026`, and v023 to v025 were judged by v026's search in the note too); from v027 on, each release by the build of its own tag.

v028's row reads its 158 ranking games only (1 left out as unusable): the collection had played no test games with it yet. It lost fewer of them (38%) than the earlier releases lost of theirs, with about as many large misses and foreseen large removals as v025, and more HQ threats not foreseen than v026 (0.7% against 0.2%, 16 plies).

v036's row reads 80 games, all against zasmu (the data branch holds 61 test games and 20 replays of v036, none of its ranking games; one game has no judged ply): since [ADR 0061](../../../../docs/adr/0061-daily-collection-against-zasmu.md) the collection plays the leader. Against the strongest player, it is not comparable with the rows above, which read mostly ranking games against the whole league; the releases from v029 to v035 have no row.

v037's row, added with v038's, reads 1,078 games: 61 of its ranking games against the league, 969 test games against zasmu and 48 replays (two games have no judged ply). v038's reads 195 games against zasmu (177 test games and 20 replays, none of its ranking games; two have no judged ply). The two read about the same: large misses 2.0% for v038 against 2.3%, foreseen large removals 2.6% against 2.8%, HQ threats not foreseen 1.4% against 1.2%, with 87% of v038's games lost against 81% of v037's, which include ranking games against weaker players.

v039's row reads 208 games: its 160 ranking games against the league (submission 41913455, fetched into a copy of the data branch for [2026-12-04-v039-losses.md](2026-12-04-v039-losses.md)), and the collection's 30 test games and 20 replays against zasmu (two games have no judged ply). With most of its games against the league, it compares with v037's row more than v038's: large misses 2.4% against 2.3%, foreseen large removals 1.9% against 2.8%, HQ threats not foreseen 1.1% against 1.2%. Judged the same way, v038's 557 games (its 160 ranking games and the collection's 397; 551 with a judged ply) read 2.6%, 2.5% and 1.2%.

The rows of v046 to v050 were added on 2026-12-25. v046's games are 1,418 test games, 234 ranking games and 77 replays, 1,520 of them against zasmu; v047's are 274 test games and 19 replays, all against zasmu; those of v048 to v050 are their ranking games against the league (submissions 42092663, 42094365 and 42098421, those of v048 and v049 fetched into copies of the data branch), v049's with 6 test games.

From v047 on a network gives the score, and a miss is counted from 50 points of the release's own score, so the large misses do not compare with the rows above. Among the network's releases they are 5.3% to 8.7%, with no trend; for v050, 103 of 136 came when the score was already beyond 200 points either way. What compares is what happened on the board: an HQ threat the search had not foreseen fell from 1.1% of v046's plies to 0.2% or less.

The rows of v051 and v052, added on 2026-12-26, read their ranking games against the league (submissions 42101256 and 42106222). The data branch holds v051's without the release's name, given in a copy; v052's were fetched into a copy. They read as the other releases with a network: HQ threats not foreseen 0.3% and 0.1%, large misses 7.2% and 8.0%. v053's row, of its ranking games (submission 42113696), reads the same: 0.2% and 6.8%; its foreseen large removals, 3.6%, are above v052's 2.2%.

v054's row, added on 2026-12-27, reads its ranking games (submission 42119650; one game has no judged ply). Its large misses, 4.5%, are the fewest of the releases with a network (v053: 6.8%), and its foreseen large removals, 3.8%, the most (v053: 3.6%). v054's search is the first that asks for the opponent's whole turn once it is out of ideas, and it is its own judge: how much of the fall comes from a better forecast and how much from better play was not looked into.

v055's row, added on 2026-12-30, reads its ranking games (submission 42128525). It is a little above v054's in all three: large misses 5.5% against 4.5%, foreseen large removals 4.1% against 3.8%, 4 HQ threats not foreseen against 2. With 171 games against 159, none of these gaps is clear of chance.

v056's row, added on 2026-12-31, reads its ranking games (submission 42164473). All three numbers are a little under v055's: large misses 5.1% against 5.5%, foreseen large removals 2.6% against 4.1%, 3 HQ threats not foreseen against 4. Only the removals differ by more than chance would often do (43 of 1,684 plies against 76 of 1,858).

v057's row, added on 2027-01-01, reads its ranking games (submission 42168724). Its large misses, 4.1%, are the fewest of the releases with a network (v054: 4.5%), its foreseen large removals, 2.2%, a little under v056's, and its HQ threats not foreseen, 9 plies, the most of these releases (v056: 3). A likely reason, not checked: since v057 such a threat no longer counts as half a loss ([E228](../../journal/E228-the-turn-and-the-freezes.md)), so its search accepts more of them. It lost 14% of these games, v056 16%.
