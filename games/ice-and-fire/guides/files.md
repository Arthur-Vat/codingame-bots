# Files of this game

What each file and folder holds.

## Layout

| Path | What it is |
| --- | --- |
| [RULES.md](../RULES.md) | The rules in our own words, with sources |
| [MAP_GENERATOR.md](../MAP_GENERATOR.md) | How the source draws a map: the spec of our referee's generator ([ADR 0041](../../../docs/adr/0041-ice-and-fire-source-maps-from-a-spec.md)) |
| [MODEL.md](../MODEL.md) | The game as a search problem |
| [research/](../research/README.md) | What strong bots do; the [early game](../research/early-game.md), [towers and threats](../research/towers-and-threats.md), and the CodinGame studies |
| [RELEASES.md](../RELEASES.md) | Every release, its SPRT and its CodinGame rank; generated from the journal ([ADR 0072](../../../docs/adr/0072-results-once-tables-generated.md)) |
| [guides/](.) | One page per topic, from the [README](../README.md) |
| [ROADMAP.md](../ROADMAP.md) | The game's stages in the [new-game lifecycle](../../../docs/NEW_GAME.md), and open questions |
| [referee/](../referee/) | `ice-and-fire-referee`: readable rules, with a map generator that reproduces the source's maps; used by the arena |
| [engine/](../engine/) | `ice-and-fire-engine`: the fast engine for bots, standard library only, with parity tests against the referee |
| [policy/](../policy/) | `ice-and-fire-policy`: the greedy turn policy and input/output loop of the league bots |
| [tactics/](../tactics/) | `ice-and-fire-tactics`: cheapest chain of trainings (aware of towers), cut finder, static evaluation; its weights and cut scores are placeholders for later experiments |
| [opening/](../opening/) | `ice-and-fire-opening`: the early game (the crate docs list its parts); `plan` plays its planned opening |
| [early/](../early/) | `ice-and-fire-early`: early-game measures of a map and a side, and the [zasmu-likeness score](../research/codingame/2026-11-19-zasmu-likeness.md) |
| [arena/](../arena/) | `ice-and-fire-arena` and `ice-and-fire-arena-early` ([guide](arena.md)) |
| [review/](../review/) | `ice-and-fire-review`: studies of recorded and CodinGame games ([guide](reviews.md)) |
| [trainer/](../trainer/) | `ice-and-fire-trainer`: fits the plan bot's networks and packs them ([guide](training.md)) |
| [openings/](../openings/README.md) | Opening suites: the top players' positions, to compare a bot from the same starts |
| [capabilities/](../capabilities/README.md) | Capability tests drawn from CodinGame games, and the releases' scores |
| [studio/](../studio/) | `ice-and-fire-studio`: the studio's adapter ([below](#studio)) |
| [ladder/](../ladder/) | `ice-and-fire-ladder`: the reference ladder; its play does not change once merged, since the bots and their ratings are built from it |
| [bots/](../bots/) | The bots ([guide](bots.md)) |
| [journal/](../journal/README.md) | One entry per experiment |
| [releases/](../releases/) | The released bots, one file each, pasted into CodinGame; never changed |
| [evaluation.env](../evaluation.env) | Settings of the arena, SPRT and league; its comments explain each |
| [codingame-seeds.txt](../codingame-seeds.txt) | The 10 maps (drawn once on 2026-11-06) of `scripts/codingame.sh batch`, so that batches of different releases compare ([ADR 0056](../../../docs/adr/0056-codingame-game-analysis.md)) |
| [league.jsonl](../league.jsonl), [LEADERBOARD.md](../LEADERBOARD.md) | League results, one line a pairing ([ADR 0038](../../../docs/adr/0038-incremental-league.md)), and the ratings made from them. The league runs nightly ([ADR 0049](../../../docs/adr/0049-parallel-evaluations-and-nightly-league.md)), so both can lag the branch `league-results` by up to a week |
| [ci.sh](../ci.sh) | The game's CI steps ([ADR 0029](../../../docs/adr/0029-ci-scoped-by-area-and-game.md)); its header lists them |

## Studio

The studio replays and plays this game, with a human seat (a free answer line, checked by a preview) and the releases and baseline bots: see [the studio's guide](../../../studio/guides/app.md#a-code-of-ice-and-fire) and the adapter [studio/](../studio/), whose crate docs give the frame format. Records from `ice-and-fire-arena match --records DIR` replay in its History. The board has its own SVG drawings in [themes/](../../../studio/web/src/games/ice-and-fire/themes/): pieces (default `lava`) and ground tiles (default `scandinavian`), chosen in Board settings.
