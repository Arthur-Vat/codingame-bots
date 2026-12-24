/* The browser engine, wired to the page: the wasm files next to the document, bots in module
   Workers, saved games in IndexedDB, speeds in localStorage. Loaded only when the front end uses
   this engine. */

import { workerAnalysisFactory } from './analysisFactory';
import { botsAvailable, workerBotFactory } from './bot';
import type { Reply } from './http';
import { createEngine, type Engine } from './routes';
import { keptSessions } from './kept';
import { createRules } from './rules';
import { Speed, localStorageSpeedCache } from './speed';
import { openGameStore } from './storage';
import { fetchedWasm } from './wasm';

/** A short random id in lowercase hex, like the server's. */
function randomId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(4));
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
}

let engine: Engine | null = null;

const askBeforeLeaving = (event: BeforeUnloadEvent) => event.preventDefault();

/** The page asks before being left only while a game in progress could not be kept. */
function warnBeforeLeaving(unkept: boolean) {
  if (unkept) addEventListener('beforeunload', askBeforeLeaving);
  else removeEventListener('beforeunload', askBeforeLeaving);
}

function theEngine(): Engine {
  if (engine === null) {
    // Relative to the document, so that the site can live under a subpath.
    const wasm = fetchedWasm(new URL('wasm/', document.baseURI).href);
    engine = createEngine({
      rules: createRules(() => wasm.rules()),
      wasm,
      speed: new Speed(localStorageSpeedCache()),
      makeBot: botsAvailable() ? workerBotFactory : null,
      now: () => Date.now(),
      newId: randomId,
      store: () => openGameStore(),
      makeAnalysis: workerAnalysisFactory,
      kept: keptSessions(),
      onUnkept: warnBeforeLeaving,
    });
    const { sessions } = engine;
    addEventListener('pagehide', () => sessions.flush());
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'hidden') sessions.flush();
    });
  }
  return engine;
}

export const browserEngine = {
  handle(method: string, path: string, bodyText: string | undefined): Promise<Reply> {
    return theEngine().handle(method, path, bodyText);
  },
};
