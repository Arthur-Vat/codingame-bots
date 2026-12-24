# The front end

Its commands, checks and dependencies.

## Front end

TypeScript, React and Vite, in `studio/web/`. It needs npm and Node 22 (the `engines` field of `web/package.json`, which CI follows). Run everything from `studio/web/`:

```sh
npm ci                  # install the locked dependencies
npm run dev             # the app, with reload, at http://localhost:5173 (/api goes to the server on port 8411)
npm run build           # type check, then the production build in dist/
npm run preview         # serve the production build as static files: the browser engine
npm run wasm            # build the rules, releases and baseline bots to WebAssembly
```

The checks, all run by the `Studio: front end` job of CI:

```sh
npm run licenses        # every package of the lockfile has an allowed license (licenses.json)
npm run format:check    # Prettier (npm run format fixes)
npm run lint            # ESLint
npm run typecheck       # TypeScript
npm test                # unit tests (Vitest)
npm run e2e             # browser tests (Playwright, Chromium); builds the WebAssembly files and the app, and serves it
```

To work against the real server, run `cargo run --release -p studio` in one terminal and `npm run dev` in another.

- The browser tests need no server. Most mock the API (their pages are told to use the server's engine, see [Two engines](engines.md#two-engines)). `e2e/browser-engine.spec.ts` runs the browser engine with real bots on the production build.
- `npm test` and `npm run e2e` need the WebAssembly files, so Rust with `rustup target add wasm32-wasip1`. `npm run e2e` builds them first (CI sets `E2E_PREBUILT=1` to use what it built earlier, `playwright.config.ts`); `npm test` fails and says to run `npm run wasm`. `npm run build` needs no Rust.
- `npm run wasm` is a bash script (`scripts/build-studio-wasm.sh`): on Windows use Git Bash or WSL. The local server needs none of this.
- The first `npm run e2e` on a computer needs `npx playwright install chromium`.

## Dependencies

Few, each one a choice ([ADR 0026](../../docs/adr/0026-node-for-the-studio.md)). Versions are exact, and each was published at least two weeks before it was added. Only permissive licenses, listed in `web/licenses.json`; `web/scripts/check-licenses.mjs` refuses a package without a license or with another one.

The lockfile is made with npm 11: npm 10 (shipped with Node 22) fails on Vitest's peer dependencies and rewrites the lockfile on `npm install` (`npm ci` works with either). To change a dependency, from `studio/web/`:

```sh
npx npm@11 install --save-exact <package>@<exact version> --before=<date two weeks ago, as YYYY-MM-DD>
```

Then commit `package.json` and `package-lock.json`, and run the checks above.

Dependabot proposes minor and patch updates monthly, in one pull request. Each major version is a hand-made pull request that checks the toolchain still works (typescript-eslint's supported TypeScript, `@types/node` matching Node 22) and the licenses of new packages. A security fix that exists only in a new major is also done by hand, when GitHub reports it.
