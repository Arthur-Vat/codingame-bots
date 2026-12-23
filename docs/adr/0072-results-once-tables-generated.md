# 0072. Results are written once, in the journal entry, and the tables are generated

- Status: accepted (owner, 2026-12-23)
- Date: 2026-12-23
- Supersedes: [0062](0062-small-gains-wait-for-the-next-release.md) decision 4, for what an entry says once its gain has shipped
- Completes: [0036](0036-ranks-optional.md) decision 2 and [0047](0047-codingame-api.md) decision 5 (how a rank reaches the game's README)
- Scope: framework

## Context

An experiment's result was copied by hand into its journal entry, the journal's index and the game's README. When a release shipped several experiments, each of their entries repeated the release's result as well. On 2026-12-23, for A Code of Ice and Fire:

- recording that v046 was promoted, and its rank, took edits in 14 files (#500);
- the README's paragraph on the current release was one line of 20,213 characters, and grew with each release;
- the GitHub release of v045 linked the journal entry of another experiment, because six entries named that release and the release workflow takes the first it finds;
- the index held what no entry's header had: a short form of each hypothesis, and the screening result of the experiments whose SPRT was never run (118 of 202).

The owner asked for proposals in a form, and chose in it to generate the index and the README's release table ("Generate index and README"), to add the two missing fields to the entries ("Add two fields") and to have the entries that ship together point to one ("Point to one entry"). The other options were to generate the index only, to keep a results file per game beside the journal, or to go on by hand with shorter texts.

## Decision

1. **The header of the journal entry is the only place where an experiment's result is written by hand:** the SPRT and its Elo with the interval, the pairs, the screening, the decision, the release and the CodinGame rank.
2. **A script generates the tables from the headers:** the table of `games/<game>/journal/README.md`, and in `games/<game>/README.md` the line on the current release and a table with one row a release (its entry, its SPRT, its CodinGame rank). It writes only between marker lines; the text around them stays written by hand. The docs check fails when a generated part does not match the headers. A merge conflict inside one is settled by running the script again.
3. **The header gets two fields:** `short`, the hypothesis in a few words for the index, and `screening`, what the screenings and any earlier run said, or why no SPRT was run. A script fills them once in the existing entries of every game, from the index's rows, and changes nothing else in them.
4. **An experiment that ships in another one's release points to it:** its header has `shipped_with: ENNN` in place of `release`, `decision` and `cg_rank`, and the index shows the result of the entry it names. It keeps its own evidence, its screening and its own SPRT if it had one, and never copies the release's. So exactly one entry has the line `release: <game>-vNNN`. If that release's candidate is rejected, each entry that pointed to it gets a decision of its own again.
5. **Entries that shipped before this record keep their copies.** Those that shipped in another entry's release only get the line `shipped_with`, which the script follows rather than the copies.
6. **What other tools read keeps its form:** the row of a release's own entry ends with ``Promoted: `<game>-vNNN` ``, from which the leaderboard takes the release's experiment, and the entry has the line `release: <game>-vNNN`, which the release checks and the release workflow look for.

## Consequences

- A promoted release and its rank are recorded in one entry, and the script does the rest. The tables cannot disagree with the entries, nor with each other.
- An entry that points to another cannot be read alone for the release's result: the reader follows the link in the index.
- The script and its tests must be kept, and a header that it cannot read fails the docs check. Each experiment fills two more fields.
- The README's long paragraphs on past releases and ranks give way to the table. A fact they hold that is in no entry goes into its entry first.
- To do, in this order: the script with its tests and the docs check; the two fields and the `shipped_with` lines in the existing entries; the generated parts in place of the paragraphs written by hand; then the entry templates, `docs/WORKFLOW.md` and the skills `run-experiment` and `deliver-release`, which say to edit the index and the README by hand.
