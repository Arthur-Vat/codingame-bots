# The plan bot: code map

How the released bot (`ice-and-fire-bot-plan`) is put together. What it does and why is in the crate docs at the top of [src/main.rs](src/main.rs) and in the [journal](../../journal/README.md). Many constants are switches kept from experiments and left off: each constant's comment says so.

## One turn

1. `main` builds the opening (`opening`, `opening_of`) and calls `session::play` with `limit`. With `--features analysis`, `analysis::main_if_asked` runs first.
2. `session::play` reads the input through `ice_and_fire_policy::io::turns` and `State::read`, and asks `strategy::guide` (off).
3. It calls `search::think`, or `think_with` when there is a guide. `think` is `think_with` with no guide.
4. `think_with` applies the mine switches of `mines` before the search (`spend`, `seed`, `invest`) and `tower_to_mine` after it (all off), around `think_in`.
5. `think_in` returns a `lethal` move or chain if there is one.
6. From `HANDOVER_TURN` on it calls `Planned::end`. While `Planned::playing`, `Planned::turn` plays the opening (crate [opening](../../opening/)) and the turn ends here.
7. Else it loops over `Search::climb`, or `Search::forced` once no first action is left. A climb takes its actions from `actions::generate_with` (the root) or `generate`, adds `blockers`, and tries them in `Search::pass`, which scores with `Search::score`, `rate` and `value` (`net::score`).
8. After a climb, `Search::answers` gets the opponent's replies (`Search::replies`: `chain_to`, `cuts::cuts`, `greedy_turn`, and climbs from its seat), and `remember` keeps them.
9. The plan is chosen by `Search::final_score`; its replies are searched if they were not; `Search::near_tie` breaks near ties. Then, only when the climbs ended before their limit of time or tries (`ended_early` in `think_in`; `LEAN_DEPTH` has `free: true`), `Search::lean_step` compares that choice with the best other plan by our next turn (`think_in` at each leaf).
10. The chosen commands are applied again on a copy of the state, and `session::play` prints them with `answer_line` and a debug line on stderr.

## Files (under `src/`)

| File | What it holds |
| --- | --- |
| `main.rs` | `main`, `limit`, the time budgets (`BUDGET_MS`, `FIRST_BUDGET_MS`, `SOFT_SHARE`, `THINK_SCALE`), the opening's settings (`OBJECTIVE`, `ORDER`, `OPENING_TURNS`, `TIE_PICK`) |
| `session.rs` | `play`: the loop over turns |
| `search.rs` | `think`, `think_with`, `think_in`, `lethal`; `Search` with `climb`, `pass`, `replies`, `answers`, `final_score`, `near_tie`, `lean_step`, `deepen`; `Limit`, `Thought`, `Plan`, `Reply`, `Lean`, `Leaf`; `remember`; the search's constants |
| `search/steer.rs` | `Steer`: offers and orders moves by the unit types of `types.rs` (off) |
| `search/judge.rs` | `Judged`, `set_played`, `take`, `observe`: how the search scores a plan it did not find (analysis builds only) |
| `actions.rs` | `Action`, `generate`, `generate_with`: the moves, trainings, buildings and macro actions; `guards`, `fall_back`, `rush`, `defend`, `spot_chains` |
| `cuts.rs` | `cuts`: `ice_and_fire_tactics::cut::cuts` behind a cache |
| `eval.rs` | The hand-made evaluation, which scored the leaves before E218 and which the analysis modes still use: `eval`, `eval_with`, `eval_key` (the cache); `WEIGHTS`, `PHASE_WEIGHTS`, `TERMS`; one function a term, such as `threat_points`, `shape`, `strong_units`, `idle`, `stuck`, `mines`, `wall`, `cut_threat`, `kill_threat`; `reach`, `exposed`, `threatened` |
| `net.rs` | `score`, the learned evaluation that scores the search's leaves (E218): `planes` and `globals` (what the network reads), `Net` (its layers), `Last` and `follow` (the sums kept from one leaf to the next), `load` |
| `net/weights.rs` | `WEIGHTS`, packed; written from a fit, never by hand |
| `mines.rs` | `spend`, `invest`, `seed`, `tower_to_mine`: mines and spots at the root (all off); `worst_cut`, `best_cut` |
| `strategy.rs` | `Guide`, `Settings`, `guide`, `guide_with`: objectives added to the search (off: `STRATEGY` is false) |
| `strategy/objectives.rs` | `Objective`, `objectives`, `counted` |
| `strategy/race.rs` | `Race`, `race`: who reaches each objective first |
| `strategy/roles.rs` | `Roles`, `Memory`, `assign`: which unit goes where |
| `strategy/turn.rs` | `strategic_turn`, `pieces`, `Rules` |
| `types.rs` | `Typing`, `Key`, `Kind`, `Table`, `prior`: unit types and the table of zasmu's actions |
| `types/table.rs` | `TABLE`, packed; written by the analysis mode `types-table`, never by hand |
| `analysis.rs` | `main_if_asked`, `bank`, `read_bank`, `Position`, `ready`, `plan` (analysis builds only) |
| `analysis/*.rs` | one mode each: `explain`, `frontline` (mode `strategy`), `guide`, `judge`, `speed`, `surprise`, `terms`, `typing` (`types`, `types-table`) |

The search uses `actions`, `cuts`, `net` and `strategy::Guide`; `net` uses the cache key and the cut count of `eval`. `actions` and `mines` use the reach of `eval`. `strategy` uses `eval` and `actions`. The engine, the opening, the greedy turn and the tactics (chains, cuts, the shared evaluation under `eval`) are other crates of the game.

## To change X, look at Y

| Change | Where |
| --- | --- |
| What the network reads | `planes` or `globals` in `net.rs`, then a new fit: the weights hold for one set of inputs only. An input that reads something new of the position adds it to `eval::eval_key`, or the cache returns stale values. |
| A term of the hand-made evaluation | `eval.rs`: its function and constants, its line in `eval_with`; then `analysis/terms.rs` (`raw`, `fixed`, `NAMES`) and `analysis/explain.rs` (`terms`, which does not list every term). The basic terms (gold, income, cells, units, towers, pressure) are computed in `ice_and_fire_tactics::eval` (`side_parts_with`, `pressure`) and only weighed in `eval.rs`. A new weighted term also changes `TERMS`, `WEIGHTS` and `PHASE_WEIGHTS`. A term that reads something new adds it to `eval_key`, or the cache returns stale values. |
| The root's candidate actions | `actions::generate_with` and `ROOT_CUTS` in `search.rs`; the blockers in `blockers_of` |
| The opponent's reply search | `Search::replies`, `answers`, `remember`; `MEMORY_CAP`, `REPLY_*`, `RELATIVE_DAMAGE` |
| Which plan is played | `Search::final_score`, `near_tie` (`NEAR_TIE`), `lean_step` (`LEAN_DEPTH`), `PREY_SHARE` |
| The opening | the constants of `main.rs` and crate [opening](../../opening/); when it hands over: `HANDOVER_TURN` in `search.rs` |
| Time limits | `main.rs`: `BUDGET_MS`, `SOFT_SHARE`, `limit`; `search.rs`: `CLIMB_SHARE`, `LEAN_MARGIN_US`, `MAX_CLIMBS` |
| Constants and switches | each next to its code, with a comment on the experiment that set it |
| Analysis modes | `analysis.rs` (`main_if_asked`, the module docs) and `analysis/`; keep `#[cfg(feature = "analysis")]` as the root `CLAUDE.md` says |

## Tests

`src/tests.rs` (the bot and the search, declared in `main.rs`), and `tests.rs` under `src/net/`, `src/types/`, `src/strategy/`, `src/search/steer/`, `src/analysis/` and its `judge/`, `surprise/` and `typing/`. The analysis tests, and some of `types/`, need `--features analysis`:

```sh
cargo test --release -p ice-and-fire-bot-plan
cargo test --release -p ice-and-fire-bot-plan --features analysis -- analysis:: types::
```
