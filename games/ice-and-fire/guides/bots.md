# The bots

Every bot of this game, what it is for, and how the league bots were measured. The released bot is `plan`: see its [code map](../bots/plan/README.md).

The input never names the league, so each league has its own bot. Bundles are `target/cg/ice-and-fire-<bot>.rs`. The four ladder bots are reference bots for the league and the studio; only `banker` was released, as `ice-and-fire-v001`.

| Bot | Strategy | Purpose |
| --- | --- | --- |
| [random](../bots/random/) | `State::random_turn`, seeded by `CG_SEED` | The smoke test's opponent. The ratings' anchor is `v001`, not this bot ([ADR 0050](../../../docs/adr/0050-league-anchor-target-and-budget.md)) |
| [wait](../bots/wait/) | Reads the input and answers `WAIT` | An always-valid opponent for the arena and CI |
| [wood3](../bots/wood3/) | The greedy policy with the Wood 3 rules | Promotion out of Wood 3 |
| [wood2](../bots/wood2/) | The same with levels 1 to 3 | Promotion out of Wood 2 |
| [wood1](../bots/wood1/) | The same, with mines on free mine spots | Promotion out of Wood 1 |
| [bronze](../bots/bronze/) | The same with all the rules: a tower by its HQ when enemy units come within 3 steps | Playing Bronze, where `rules-check` runs |
| [chain](../bots/chain/) | Bronze's turn, with the lethal chain of the shared tactics | Ladder step 1 (E001) |
| [guard](../bots/guard/) | `chain`, plus a defence of its HQ | Ladder step 2 |
| [cutter](../bots/cutter/) | `guard`, plus up to 2 cuts a turn that leave the HQ no more exposed | Ladder step 3 |
| [banker](../bots/banker/) | `cutter`, plus saving for the chain to the enemy HQ | Ladder step 4, the first release |
| [plan](../bots/plan/) | Lethal first; a planned opening (8 turns ahead, about 610 ms on the first turn); then hill climbing against the opponent's replies, with a learned evaluation | The releases since `v002`: [code map](../bots/plan/README.md), crate docs in [main.rs](../bots/plan/src/main.rs) |
| [rules-check](../bots/rules-check/) | Random turns, checking each turn's input against our engine; logs the map | Checking our rules on CodinGame ([how](codingame.md#checking-the-rules-on-codingame)) |
| [timing](../bots/timing/) | Bronze's turn without taking the HQ, holding each answer longer | Measuring CodinGame's time limit and speed, in the IDE only ([how](codingame.md#measuring-the-time-on-codingame)) |

The league bots' policy does no search and takes a few ms a turn (tested under 20 ms). It is a means of promotion, not a strong bot.

It was measured on 2026-10-19 over 200 maps in each seat (Rust 1.90.0 and current, release build), each bot in its own league against the reference referee (`cargo test -p ice-and-fire-policy --release`). In each of Wood 3, Wood 2, Wood 1 and Bronze, it won 400 of 400 games against `WAIT` and 400 of 400 against random turns.

The source has a boss for each league up to Bronze and none above: `config/level1/Boss.py3` (Wood 3), `config/level2/Boss.py3` (Wood 2), `config/level3/Boss.py3` (Wood 1) and `config/Boss.cpp` (the default, which plays in Bronze). They are GPL, so they are neither copied nor translated here.

On 2026-10-19 they ran unchanged outside the repository, through a local arena build whose referee played each league's rules, on the maps of ADR 0041, at CodinGame's exact limits: 100 seat-swapped pairs per league. Each bot won 200 of 200 games, with no timeout, crash or invalid answer on either side. CodinGame's bosses may differ from the source's.
