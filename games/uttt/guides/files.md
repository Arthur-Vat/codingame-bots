# Files of this game

What each file and folder holds.

| Path | What it is |
| --- | --- |
| [RULES.md](../RULES.md) | The rules in our own words, with sources |
| [MODEL.md](../MODEL.md) | The game as a search problem: numbers, a formal model, what follows for bots |
| [RELEASES.md](../RELEASES.md) | Every release, its SPRT and its CodinGame rank; generated from the journal ([ADR 0072](../../../docs/adr/0072-results-once-tables-generated.md)) |
| [LEADERBOARD.md](../LEADERBOARD.md), [league.jsonl](../league.jsonl) | The ratings of the releases, and the league results they come from |
| [guides/](.) | One page per topic, from the [README](../README.md) |
| [ci.sh](../ci.sh) | The CI steps only this game needs |
| [ROADMAP.md](../ROADMAP.md) | The game's stages in the new-game lifecycle ([playbook](../../../docs/NEW_GAME.md)) |
| [research/](../research/README.md) | Sources and approaches, set beside what the journal learned |
| [RETROSPECTIVE.md](../RETROSPECTIVE.md) | What worked, what cost more, and changes proposed for the next game |
| [referee/](../referee/) | Readable reference implementation of the rules, driven by the arena |
| [engine/](../engine/) | Fast implementation of the rules for bots: bitboards, no allocation, random and decisive playouts, and the NNUE (`nnue`); the class and pattern policies are in [policy/](../policy/) |
| [analysis/](../analysis/) | `uttt-analysis`: the analysis program ([guide](analysis.md)): a JSON request in, JSON lines of reports out, natively or as WebAssembly for the studio ([ADR 0032](../../../docs/adr/0032-analysis-engine.md)) |
| [arena/](../arena/) | `uttt-arena`: plays bots against each other through the referee |
| [trainer/](../trainer/) | `uttt-trainer`: self-play data, and training of the playout policy, the value network and the move models ([ADR 0016](../../../docs/adr/0016-self-play-training.md), [ADR 0017](../../../docs/adr/0017-value-network.md)) |
| [policy/](../policy/) | `uttt-policy`: E011's class policy (`PlayoutPolicy`, 32 move classes) and E015's pattern policy (`PatternPolicy`), their methods on `Board` (the trait `PolicyMoves`) and the searches that use them (`PolicyBoard`, `PatternBoard`), for the trainer; no bot uses them any more, which keeps their code out of the bundles |
| [value/](../value/) | `uttt-value`: E012's value network (its inputs and evaluation) and the searches that use it (`ValueBoard`, `MixBoard`), for the trainer; bots never use it, which keeps its code out of their bundles ([ADR 0017](../../../docs/adr/0017-value-network.md)) |
| [studio/](../studio/) | `uttt-studio`: the game's adapter for the studio, with no rules of its own: frames come from replaying the referee, a human's legal moves from its turn input ([ADR 0025](../../../docs/adr/0025-studio.md)) |
| [bots/](../bots/) | One crate per bot |
| [evaluation.env](../evaluation.env) | Settings of the SPRT, the league (opponents, pairs, canary) and the arena for evaluations ([ADR 0012](../../../docs/adr/0012-evaluation.md), [ADR 0038](../../../docs/adr/0038-incremental-league.md)) |
| [releases/](../releases/) | Frozen paste-ready file of each version |
| [journal/](../journal/) | One entry per experiment, with an index |
| [training/](../training/) | Reports of the training runs used, one folder per run ([ADR 0021](../../../docs/adr/0021-prune-finished-branches.md)) |
