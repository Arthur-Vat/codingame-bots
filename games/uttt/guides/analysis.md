# The analysis program

What the studio's engine runs to analyse a position.

`uttt-analysis` ([analysis/](../analysis/)) is the game's analysis program ([ADR 0032](../../../docs/adr/0032-analysis-engine.md)): it searches a position with the current engine and the settings of the latest release, counts draws, and streams, as JSON lines, the best moves with their visits, win, draw and loss chances and expected lines.

- **Settings:** the constants of [analysis/src/lib.rs](../analysis/src/lib.rs), with the bot's own network weights file; a test fails when the settings or the network differ from the newest file in `releases/`.
- **Draws:** since `uttt-v011` a leaf gets the network's expected score, which is never exactly a draw, so the draw chances count only the games the search plays to their end: in the middle game they are 0 and the win and loss chances share the draws.
- **Protocol:** [studio/README.md](../../../studio/README.md), "The analysis program". Try it:

```sh
echo '{"moves":["4 4"]}' | cargo run --release -p uttt-analysis
```

It counts iterations, not time, so the same request gives the same lines.

**Speed** with `uttt-v010`'s settings, measured on 2026-10-13 from the start position on one thread of the shared machine (it varies by about 10% between runs). These used playouts; the network's search answers the default request below in about 1.6 s instead of 2.3.

- **From the start:** about 360,000 iterations per second natively (500,000 iterations in 1.4 s).
- **Default request** (1,000,000 iterations, a report every 20,000) on a mid-game position (`["4 4","4 3","3 1","1 5"]`): about 2.3 s natively (2,068,686 nodes, 76 MB resident).
- **Node limit:** the tree stops at 8,000,000 nodes, which that position reaches after 3,886,000 iterations in about 9.7 s natively, at a peak of 284 MB resident (why this limit: `NODE_LIMIT` in [analysis/src/lib.rs](../analysis/src/lib.rs)).

**With `uttt-v012`'s settings** (E018, measured on 2026-10-14 on Claude's session), every iteration creates all the children of a node, so the tree grows far faster: the default request on that mid-game position takes about 3.5 s and ends with 7,877,979 nodes, just under the limit, at a peak of 309 MB resident; from the start, 500,000 iterations take 2.0 s and 4,185,151 nodes (165 MB).

**In the browser,** about 200,000 to 260,000 iterations per second as WebAssembly under Node (V8) through the studio's own WASI layer, so roughly 1.4 to 1.8 times slower. `scripts/build-studio-wasm.sh` builds it as `analysis.wasm` for the browser engine.

**Trap:** the test that compares the settings with the newest release checks the constants it knows (exploration, expanding all children, the minimax weight, PUCT's temperature and weight, no priors, the network) only. It does not catch a setting that a later release adds, so whoever makes a release must check that the analysis program still searches as the bot does.
