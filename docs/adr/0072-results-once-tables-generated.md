# 0072. Results are written once, in the journal entry, and the tables are generated

- Status: accepted (owner, 2026-12-23); decision 2 superseded by [0075](0075-one-page-readmes-details-in-guides.md) for the page that holds the table of releases
- Date: 2026-12-23
- Supersedes: [0062](0062-small-gains-wait-for-the-next-release.md) decision 4, for what an entry says once its gain has shipped
- Completes: [0036](0036-ranks-optional.md) decision 2 and [0047](0047-codingame-api.md) decision 5 (how a rank reaches the game's README)
- Scope: framework

## Context

An experiment's result was copied by hand into its journal entry, the journal's index and the game's README. When a release shipped several experiments, each of their entries repeated the release's result as well. On 2026-12-23, for A Code of Ice and Fire:

- recording that v046 was promoted, and its rank, took edits in 14 files (#500);
- the README's paragraph on the current release was one line of 20,213 characters, and grew with each release;
- the GitHub release of v045 linked the journal entry of another experiment, because six entries named that release and the release workflow takes the first it finds;
- the index held what no entry's header had: a short form of each hypothesis, and the screening result of the experiments that had no SPRT (130 of 202);
- the index still called E100 pending although its entry said promoted, so the leaderboard named no experiment for its release, v034.

The owner asked for proposals in a form, and chose in it to generate the index and the README's release table ("Generate index and README"), to add the two missing fields to the entries ("Add two fields") and to have the entries that ship together point to one ("Point to one entry"). The other options were to generate the index only, to keep a results file per game beside the journal, or to go on by hand with shorter texts.

## Decision

1. **The header of the journal entry is the only place where an experiment's result is written by hand:** the SPRT and its Elo with the interval, the pairs, the screening, the decision, the release and the CodinGame rank.
2. **A script generates the tables from the headers:** the table of `games/<game>/journal/README.md`, and in `games/<game>/README.md` the line on the current release and a table with one row a release (its entry, its SPRT, its CodinGame rank). It writes only between marker lines; the text around them stays written by hand. The docs check fails when a generated part does not match the headers. A merge conflict inside one is settled by running the script again.
3. **The header gets two fields:** `short`, the hypothesis in a few words for the index, and `screening`, what the screenings and any earlier run said, or why no SPRT was run. From then on `sprt` holds the SPRT's state alone, `not run` included. A script fills both fields once in the existing entries of every game, from the index's rows. Where a row's last cell says more than the entry's decision, that note goes after the decision in `decision`; no other field changes, and no fact of the index is lost. Where a row and its entry disagree, the entry is right.
4. **An experiment that ships in another one's release points to it:** its header has `shipped_with: ENNN` in place of `release` and `decision`. It keeps its own evidence, its screening and its own SPRT if it had one (else `sprt: not run`, and `none` for the Elo and the pairs), and never copies the release's. It has a `cg_rank` only for a probe of its own ([0060](0060-probe-submissions.md)). So, among the entries written from now on, exactly one has the line `release: <game>-vNNN`. If that release's candidate is rejected, each entry that pointed to it gets `release: none` and a decision of its own again, except a waiting gain's, which stays as it is on its own pull request (0062, decision 5).
5. **Entries that shipped before this record keep their copies.** Those that shipped in another entry's release get the line `shipped_with` as well, which the script follows rather than the copies. Among them, an Elo equal to that of the entry named is a copy, and any other is the entry's own SPRT.
6. **The generated rows:**
   - A release's own entry shows ``Promoted: `<game>-vNNN` `` in the index's last cell, from which the leaderboard takes the release's experiment. It accepts one such row a release.
   - An entry that points to another shows ``Shipped in `<game>-vNNN` with ENNN`` there, with a link to that entry, and its own SPRT, if it had one, and screening.
   - The README names the newest release file as the current release, and says "SPRT pending" as long as its entry does.
   - The README's rank is the start of `cg_rank`, up to its first colon: the league, the rank, the score and the date. When a release is ranked again, the latest ranking comes first in `cg_rank`.

## Consequences

- A promoted release and its rank are recorded in one entry, and the script does the rest. The tables cannot disagree with the entries, nor with each other.
- An entry that points to another cannot be read alone for the release's result: the reader follows the pointer.
- The script and its tests must be kept, and a header that it cannot read fails the docs check. Each experiment fills two more fields.
- The README's long paragraphs on past releases and ranks give way to the table. A fact they hold that is in no entry goes into its entry first.
- To do, in this order: the script with its tests and the docs check; the two fields and the `shipped_with` lines in the existing entries; the generated parts in place of the paragraphs written by hand; then what says to edit the index or the README by hand, or to copy a release's result: the entry templates and the rules at the top of each journal's README, `docs/WORKFLOW.md`, the skills `run-experiment` and `deliver-release`, and `scripts/submit-release.sh`, which also adds a new ranking after the earlier one.
