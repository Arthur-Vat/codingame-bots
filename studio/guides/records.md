# Games kept

Saved games, and games of the arena and of GitHub runs.

## Saved games

One JSON file per game in `<data>/history/` (default `studio/data/history/`), named `<game>-<unix time>-<12 hex digits of a hash of the record>.json`. The folder is never committed ([ADR 0027](../../docs/adr/0027-game-records.md)) and nothing backs it up: export what matters (`GET /api/history/{id}`). The listing reads every file each time, fine for a few thousand games.

## Arena games

The second set of the History tab (`#/game/<game>/history/arena`): bot games played on GitHub, read-only ([ADR 0031](../../docs/adr/0031-arena-games-archive.md)). They are the SPRT and league samples that the [archive workflow](../../.github/workflows/archive.yml) keeps, one archive per game, each record checked with the referee. The Pages workflow publishes them in `arena-games/` (`scripts/arena-archive.sh site`, merging with `studio-archive`): `index.json` (`{"format":1,"rows":[...]}`, rows as `GET /api/history`) and `records/<id>.json`. The site is rebuilt when an archive changes; without one the build only warns.

- **Where they are read** (`web/src/arena.ts`): the browser engine from its own site; the local server's front end from <https://arthur-vat.github.io/codingame-bots/arena-games/>, so it needs a network connection.
- `index.json` is fetched once per page and checked (bad rows are left out and counted), and rows are filtered with `POST /api/filter`. A record is fetched only when opened, saved or exported; the analysis board checks it with `POST /api/view`. **Save to history** makes it one of your games (source "Arena samples").
- No import and no delete in this set.
- A missing `index.json` (404, or a fallback page) means none published yet; an unreachable site or damaged index is an error naming the URL.
- With `npm run dev` or `preview` the list is empty; to try it, put an archive built by `studio-archive` in `web/public/arena-games/` (not committed).

## Games from GitHub runs

SPRT and league runs keep a sample of their games (about 10 per step or pair of bots, [ADR 0027](../../docs/adr/0027-game-records.md)). From the run's page, download the artifact `game-records-<game>` (`league-game-records-<game>` for the league), unzip it, and use History, then Load game files. Artifacts expire after 30 days; releases' games are also kept as arena games.

### Building an archive of arena games

```sh
cargo run --release -p studio --bin studio-archive -- --out DIR [--game GAME] INPUT...
```

It builds the arena archive ([ADR 0031](../../docs/adr/0031-arena-games-archive.md)) from folders of records (unzipped artifacts, an earlier archive): every `.json` in the `INPUT`s and subfolders (not `index.json`, dot names or symbolic links), replayed with the referee as `POST /api/history` does, each game kept once by id (the first input wins). Any failure writes nothing, exits 1 and names every failing file. `DIR` must not exist or be empty; `--game` accepts that game only. See `--help`.
