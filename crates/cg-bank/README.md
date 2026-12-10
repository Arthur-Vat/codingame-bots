# cg-bank

The game-agnostic core of position banks by theme. A tool crate: it uses `serde` and `serde_json` and never ends up in a bot.

## What a theme bank is

A bank is a set of key positions for one theme of a game (an opening, mines, ...), each with proposals (candidate answers from several proposers), facts measured for each proposal, labels (the owner's picks, a model panel's, rules', automatic ones), the calibration of the panel against the owner, and the scores of bot releases. The parts that do not depend on a game, and where bias errors hide, are here. Positions, proposers, measures and the board's rendering are the game's, in the game's crates.

## Stages and files

Each stage reads the files of the stage before and writes JSONL whose first line is a header (`record::Header`: stage, theme, theme version, tool commit, seeds, data commit, the fingerprints of its inputs, split salt). A stage refuses to run on an input that changed since the previous stage wrote its header (`record::check_inputs`).

| Stage | Does | In this crate |
| --- | --- | --- |
| select | finds candidate positions in recorded games | the game's; `split` marks each game |
| propose | each proposer answers each position | the game's |
| measure | facts for each proposal | the game's |
| draw | picks the positions of a page, balanced and seeded | `draw`, `rng` |
| render | writes the pick page | `page` (data), the game's HTML |
| label | picks, verdicts, mistakes; append-only | `labels` |
| calibrate | panel against owner; default source | `calibrate`, `stats` |
| score | releases against the labels | the game's, with `stats` |

## Bias controls enforced here

- Held-out third (`split::held_out`): a game's side is a hash of a salt and its number; the held-out third is never used to tune rules or thresholds.
- Seeded, named random streams (`rng::stream`): one master seed in the header, one stream per purpose.
- Balanced draws (`draw::draw`): equal quotas over the product of the balanced axes, at most one position per game by default, an optional miss:reach ratio per cell, a seeded presentation order, shortfalls reported.
- Unannounced repeats (`draw::repeats`), mirrored and reordered, to measure a labeller's own consistency.
- Slots from a seeded shuffle, sources revealed only after the pick (`page::PagePosition`).
- Append-only labels (`labels`): no update, no delete; an import adds lines only; the owner's labels win over any other source; a verdict is never read as a pick.
- Intervals that respect dependence (`stats`): Wilson for counts, a bootstrap over games, not positions; Cohen's kappa for agreement.
- The calibration rules as named constants (`calibrate`): adopt the panel at 17 of 20 confident agreements and 80 % of its mistakes holding; 14 to 16 earns a second round; a default source needs 12 picks and a lead of 4. Merged proposals count for each of their sources, with exclusive picks reported beside.

Adding a field to a record is compatible (keep unknown fields with `serde_json::Value` where a stage passes records on); renaming one is not and needs a new `theme_version`.

## How a game adds a theme

1. Pick a theme name and write `theme_version` 1 into every header.
2. Implement select: positions with a stable `pid`, the `game`, `strata` axes for the balance, and the split from `split::split_of`.
3. Implement the proposers and the measures as stages writing their JSONL with `record::write_jsonl`.
4. Call `draw::draw` with the axes to balance, then `draw::repeats`; supply the mirroring for `Mirrored` repeats.
5. Build `page::PagePosition` for each position and render it.
6. Append labels with `labels::append`, import others with `labels::import`, read the result with `labels::effective`.
7. Calibrate the panel with `calibrate::adoption` and `calibrate::default_source`, then score releases on the labelled positions, with `stats` intervals over games.

Run `cargo test -p cg-bank` for the tests.
