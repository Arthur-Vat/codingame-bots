# The plan bot: code map

How the released bot (`ice-and-fire-bot-plan`) is put together. What it does and why is in the crate docs at the top of [src/main.rs](src/main.rs) and in the [journal](../../journal/README.md). Many constants are switches kept from experiments and left off: each constant's comment says so.

## One turn

1. `main` calls `session::play` with `limit`. With `--features analysis`, `analysis::main_if_asked` runs first.
2. `session::play` reads the input as it is, unchecked (`State::trusted`), and calls `search::think_from`, with what the last turn's short games found (`Next`).
3. `think_from` is `think_in` with the short games (step 7), started from the nearest of the last turn's; their own searches run `think_in` without them.
4. `think_in` returns a `lethal` move or chain if there is one.
5. Else it loops, from the first turn on (a planned opening played the first turns up to v049, E221), over `Search::climb`, or `Search::forced` once no first action is left. The climbs disregard the opponent's replies; what corrects their plans counts them (E229). A climb takes its actions from `actions::generate`, adds `blockers`, and tries them in `Search::pass`, which scores with `Search::score`, `rate` and `value` (`net::score`).
6. After a climb, `Search::answers` gets the opponent's replies (`Search::replies`: `chain_to`, `cuts::cuts`, and climbs from its seat), and `remember` keeps them. Once no forced first action is left, `Search::deepen` looks for a worse reply to the best plan (E224); if it finds one, the plans are ranked again and the search goes on, without climbing again from the first actions already tried (E229). Every `MEND_EVERY` climbs, `Search::mended` takes one command out of the best plan and goes on from the rest (`refill`), against the replies.
7. The plan is chosen by `Search::final_score`; its replies are searched if they were not. A plan's value before any reply counts for a share of its score (`Search::mixed`, `HOPE`). Then `Search::play_on` compares that choice with the best other plans (`compared`) by a short game from each: the opponent's turn, then ours, each found by `think_in` (E224); `crossed` tries each answer in the other games, and `repaired` mends the best plan when the opponent's hurt it (E226). The climbs stop early enough to leave these games `PLAY_SHARE` of the turn.
8. The chosen commands are applied again on a copy of the state, and `session::play` prints them with `answer_line` and a debug line on stderr.

## Files (under `src/`)

| File | What it holds |
| --- | --- |
| `main.rs` | `main`, `limit`, the time budgets (`BUDGET_MS`, by the freezes seen in the game, `HURRY_MS`, `FIRST_BUDGET_MS`, `SOFT_SHARE`, `THINK_SCALE`) |
| `session.rs` | `play`: the loop over turns |
| `search.rs` | `think_from`, `think_in`, `lethal`; `Search` with `climb`, `mended`, `refill`, `mixed`, `pass`, `replies`, `answers`, `deepen`, `probed`, `final_score`, `crossed`, `repaired`, `play_on`; `Limit`, `Thought`, `Plan`, `Reply`, `Start`, `Next`; `compared`, `remember`; `watch`, which counts the machine's freezes (E228); the search's constants |
| `search/judge.rs` | `Judged`, `set_played`, `take`, `observe`: how the search scores a plan it did not find (analysis builds only) |
| `search/playouts.rs` | `run`: positions of the bot's own games, for the training ([guide](../../guides/training.md)); `see` and `offer` take them from the search (analysis builds only) |
| `actions.rs` | `Action`, `generate`: the moves, trainings, buildings and macro actions |
| `cuts.rs` | `cuts`: `ice_and_fire_tactics::cut::cuts` behind a cache keyed by what its answer reads (E224) |
| `eval.rs` | `eval_beside`, the hand-made evaluation added to the networks' score; `WEIGHTS`, `TERMS`; `eval_words`, a position's key; its terms, such as `threat_points`, `front_threes`, `goal`; `reach`, `exposed`, `threatened`, `exposed_cut` |
| `eval/whole.rs` | `eval`, `eval_with`: the hand-made evaluation as a whole, with the terms that earned nothing beside the networks, such as `stuck`, `wall`, `shape`, `idle`, `mines`, `cut_threat`, `kill_threat` (analysis builds only) |
| `net.rs` | `score`, the learned evaluation that scores the search's leaves (E218): `globals` (the numbers that the networks read beside the cells), `Net` (the layers of one), `Last`, `Ring` and `Rings` (the sums kept of the last six leaves, of which the next one starts from the nearest), `score_between` (the mean of the networks, the large one counting twice: `BESIDE`; or the small one's guess when it settles the comparison: `trust` and `settles`), `load`, `start` |
| `net/cells.rs` | The cells as the networks read them (E227): `digits` and `on`, a cell's kind and the bitboards it stands for; `Rows`, the row of weights of each kind in each cell, made the first time it is met; `Cells` and `follow`, what changes from one leaf to the next |
| `net/near.rs` | The correction of the networks' mean (E226): `Near`, one layer that reads each cell with its neighbours; `Seen`, its sums kept from one leaf to the next; its weights in `net/near/weights.rs` |
| `net/known.rs` | `known`: what the training must know of a position besides its state (analysis builds only) |
| `net/weights.rs` | `WEIGHTS`, packed; written by `ice-and-fire-trainer pack`, never by hand |
| `strategy.rs` | declares the three below: what the sides may fight for (analysis builds only) |
| `strategy/objectives.rs` | `Objective`, `objectives`, `counted` |
| `strategy/race.rs` | `Race`, `race`: who reaches each objective first |
| `strategy/roles.rs` | `Roles`, `Memory`, `assign`: which unit goes where |
| `types.rs` | `Typing`, `Key`, `Kind`, `Table`, `prior`: unit types and the table of zasmu's actions (analysis builds only) |
| `types/table.rs` | `TABLE`, packed; written by the analysis mode `types-table`, never by hand |
| `analysis.rs` | `main_if_asked`, `bank`, `read_bank`, `Position`, `plan` (analysis builds only) |
| `analysis/*.rs` | one mode each: `explain`, `frontline` (mode `strategy`), `judge`, `speed`, `surprise`, `terms`, `typing` (`types`, `types-table`) |

The search uses `actions`, `cuts` and `net`; `net` uses the key, the cut count and `eval_beside` of `eval`. `actions` uses the reach of `eval`. The engine and the tactics (chains, cuts, the shared evaluation under `eval`) are other crates of the game.

## To change X, look at Y

| Change | Where |
| --- | --- |
| What the network reads | `digits` and `on` in `net/cells.rs` or `globals` in `net.rs`, and the same in [`inputs.rs`](../../trainer/src/inputs.rs), then a [new fit](../../guides/training.md): the weights hold for one set of inputs only. An input that reads something new of the position adds it to `eval::eval_words`, or the cache returns stale values. |
| A term of the hand-made evaluation | `eval.rs`: its function and constants, its line in `terms`; then `analysis/terms.rs` (`raw`, `fixed`, `NAMES`) and `analysis/explain.rs` (`terms`, which does not list every term). The basic terms (gold, income, cells, units, towers, pressure) are computed in `ice_and_fire_tactics::eval` (`side_parts_with`, `pressure`) and only weighed in `eval.rs`. A new weighted term also changes `TERMS` and `WEIGHTS`. A term that reads something new adds it to `eval_words`, or the cache returns stale values. |
| The root's candidate actions | `actions::generate`, and `ROOT_CUTS` and `blockers` in `search.rs` |
| The opponent's reply search | `Search::replies`, `answers`, `deepen`, `probed`, `remember`; `MEMORY_CAP`, `REPLY_*` |
| Which plan is played | `Search::final_score`, `HOPE`, `play_on` (`PLAYED`, `PLAY_WEIGHTS`, `PLAY_BEHIND`, `MEND_*`), `likely` |
| Time limits | `main.rs`: `BUDGET_MS`, `HURRY_MS`, `SOFT_SHARE`, `limit`; `search.rs`: `watch`, `PLAY_SHARE`, `PLAY_THEIRS`, `PLAY_MARGIN_US`, `CLIMB_SHARE`, `MAX_CLIMBS` |
| Constants and switches | each next to its code, with a comment on the experiment that set it |
| Analysis modes | `analysis.rs` (`main_if_asked`, the module docs) and `analysis/`; keep `#[cfg(feature = "analysis")]` as the root `CLAUDE.md` says |

## Tests

`src/tests.rs` (the bot and the search, declared in `main.rs`), and `tests.rs` under `src/search/`, `src/net/`, `src/eval/`, `src/types/`, `src/strategy/`, `src/analysis/` and its `judge/`, `surprise/` and `typing/`. Those of `analysis/`, `types/`, `strategy/` and `eval/` need `--features analysis`:

```sh
cargo test --release -p ice-and-fire-bot-plan
cargo test --release -p ice-and-fire-bot-plan --features analysis
```
