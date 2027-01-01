# The published site

On GitHub Pages: its deployment, licenses, offline play, and the isolation a page needs to run bots.

## On GitHub Pages

Published at <https://arthur-vat.github.io/codingame-bots/>. Anyone with the link can use it. It has no accounts, sends nothing anywhere (it only downloads the site's own public files), stores nothing outside the visitor's browser, draws its own boards and copies nothing from CodinGame.

- **First visit.** The page reloads once by itself (see [Isolation](#isolation)).
- **Browsers.** Tested in Chromium (Chrome, Edge). Others should work with cross-origin isolation, module Web Workers and the vector instructions of WebAssembly, which the bots use (Chrome 91, Firefox 89, Safari 16.4 or later); Firefox and Safari have not been tested.
- **Saved games** stay in that browser (see [Two engines](engines.md#two-engines)). To keep one, press Export file; "Load game files" in the History tab imports it again, here or with the local server.
- **Deployment.** The [Pages workflow](../../.github/workflows/pages.yml) redeploys from `main` when something the site contains changes, and by hand from the Actions tab. Pull requests never deploy: CI builds the same site and runs `npm run notices`.
- **The owner's one-time setting** (Claude's sessions cannot make it): **Settings → Pages → Build and deployment → Source: GitHub Actions**. Until then the deployment fails.

### Licenses

The "Licenses" link at the foot of the home page opens `THIRD-PARTY-NOTICES.txt`: the licenses of the bundled npm packages (Vite included, since it adds module preload helpers), Rust crates, Rust standard library and wasi-libc ([ADR 0030](../../docs/adr/0030-studio-on-github-pages.md), decision 7). Beside it, `rust-library-copyright.html` is Rust's own notice, copied unchanged from the toolchain.

- wasi-libc's license files are not in the toolchain: they are kept in `web/scripts/licenses/wasi-libc/`, from a named commit.
- `npm run notices` (in `web/`, after `npm run build`, with Rust installed) writes both into `dist/`. It fails on a package or crate without a license file, or a missing toolchain notice or license text.
- `npm run build` alone needs no Rust, so with the local server the link is a 404 unless `npm run notices` was run too.

## Offline play

After one visit the site opens and plays without a network, in the browser and as an app on the home screen: both games, every bot, the saved games and their replays. Only the arena games and the licenses need the network.

- **The copy.** `npm run build` writes `offline.json`, the site's files with the start of their SHA-256 (`web/scripts/offline-list.ts`). Two seconds after it has started, the page downloads them into the browser's cache `studio-offline` (`web/src/offline.ts`): some 30 MB kept, 12 MB to download. A file is kept under its path and hash, so a later version downloads only what changed.
- **When it is used.** The network comes first, so a page online is the current version; only the files of `assets/`, whose names hold their hash, come from the copy at once. The service worker (`web/public/coi-sw.js`) answers from the copy when the network fails or has said nothing for 3 seconds, and asks the copy first for the next 30 seconds. So on a slow network, or just after a failure, the page may be the version before; the new one is downloaded meanwhile and shows at the next visit.
- **The copy is always a whole version.** The new list takes the old one's place once all its files are there and have the right hash; the page asks for them as `path?hash`, which the service worker leaves to the network. Until then, and if a download fails, the old copy answers. The version before stays too, for a page still open on it. One gap: a page that loads a new version and loses the network within the seconds its copy takes gets the old version's rules and bots.
- **What the page says.** At the foot of the home page: "Saving the games for offline play…" the first time, then "Ready to play offline". Nothing where there is no copy (no service worker, no room).
- **Its tests** (`web/e2e/offline.spec.ts`) serve the site themselves and stop the server, so that the service worker has no network either.

## Isolation

A bot reads its input with a blocking read on a `SharedArrayBuffer`, which browsers allow only on a cross-origin isolated page (`Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Embedder-Policy: require-corp`).

- The dev server sets those headers.
- A static host that cannot (GitHub Pages, `npm run preview`) is helped by `public/coi-sw.js`, our service worker that adds them to same-origin responses: the first visit registers it and reloads once (a `sessionStorage` key stops a second reload). Nothing is loaded from another origin.
- Where the page cannot be isolated (no service worker, such as some private windows), games between people, the history and replays work; a game with a bot is refused: "This browser does not let bots run on this page (cross-origin isolation is unavailable)".
