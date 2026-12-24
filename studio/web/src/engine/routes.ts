/* The browser engine's API: the routes, JSON shapes, status codes and error bodies of the local
   server (studio/guides/server.md, "API"), answered in the browser. `handle` takes what a `fetch` would
   send and gives what it would receive.

   Records travel as text: a record is stored and given back exactly as it came, and only the
   rules program reads inside it. A view, which holds a record's seeds (64-bit numbers), is sent on
   as the rules program wrote it, never parsed and written again. */

import { HttpError, errorReply, json, messageOf, type Reply } from './http';
import { RulesError, type HistoryRow } from './rules';
import { STORE_UNAVAILABLE, type GameStore } from './storage';
import { Analyses, type AnalysisFactory } from './analyses';
import { Sessions, type SessionDeps } from './sessions';
import { MISSING_FILES } from './wasm';

export interface EngineDeps extends SessionDeps {
  /** Opens the saved games' store; rejects where the browser has none. */
  store: () => Promise<GameStore>;
  /** Runs an analysis program (a Web Worker in the page). */
  makeAnalysis: AnalysisFactory;
}

export interface Engine {
  handle: (method: string, path: string, bodyText: string | undefined) => Promise<Reply>;
  sessions: Sessions;
  analyses: Analyses;
}

/** Whether `id` can be a saved game's id: `a-z`, `0-9` and `-`, as on the server. */
export function validHistoryId(id: string): boolean {
  return /^[a-z0-9-]+$/.test(id);
}

/** A body that is JSON, or the 400 saying it is not. */
export function parseBody(bodyText: string | undefined): unknown {
  try {
    return JSON.parse(bodyText ?? '');
  } catch (error) {
    throw new HttpError(400, `invalid request body: ${messageOf(error)}`);
  }
}

function field(body: unknown, name: string): unknown {
  return typeof body === 'object' && body !== null
    ? (body as Record<string, unknown>)[name]
    : undefined;
}

/** `name` when the body has it (`null` counts as absent) as a non-negative integer, else the 400. */
function optionalIndex(body: unknown, name: string): number | undefined {
  const value = field(body, name);
  return value === undefined || value === null ? undefined : index(body, name);
}

/** The string `name` of the body, or the 400. */
function text(body: unknown, name: string): string {
  const value = field(body, name);
  if (typeof value !== 'string') {
    throw new HttpError(400, `invalid request body: ${name} must be a string`);
  }
  return value;
}

/** `name` when the body has it (`null` counts as absent) as a string, else the 400. */
function optionalText(body: unknown, name: string): string | undefined {
  const value = field(body, name);
  return value === undefined || value === null ? undefined : text(body, name);
}

function index(body: unknown, name: string): number {
  const value = field(body, name);
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 0) {
    throw new HttpError(400, `invalid request body: ${name} must be a non-negative integer`);
  }
  return value;
}

export function createEngine(deps: EngineDeps): Engine {
  const { rules } = deps;
  const sessions = new Sessions(deps);
  const analyses = new Analyses({ factory: deps.makeAnalysis, now: deps.now, newId: deps.newId });
  let opened: Promise<GameStore> | null = null;

  const store = async (): Promise<GameStore> => {
    opened ??= deps.store();
    try {
      return await opened;
    } catch {
      opened = null;
      throw new HttpError(409, STORE_UNAVAILABLE);
    }
  };

  /** The rules' answer, with their refusal as a 400. */
  const ask = <T>(request: { op: string } & Record<string, unknown>): T => {
    try {
      return rules.call<T>(request);
    } catch (error) {
      if (error instanceof RulesError) throw new HttpError(400, error.message);
      throw error;
    }
  };

  /** `ask` for an answer sent on as the rules wrote it: a record's seeds stay exact. */
  const askText = (request: { op: string } & Record<string, unknown>): string => {
    try {
      return rules.callText(request);
    } catch (error) {
      if (error instanceof RulesError) throw new HttpError(400, error.message);
      throw error;
    }
  };

  const listGames = async (): Promise<Reply> => {
    const manifest = await deps.wasm.manifest();
    const games = rules.call<
      {
        id: string;
        name: string;
        human_play?: boolean;
        free_turns?: boolean;
        baselines?: string[];
      }[]
    >({ op: 'games' });
    return json(
      200,
      games.map((game) => {
        const built = manifest.games.find((entry) => entry.id === game.id);
        return {
          ...game,
          human_play: game.human_play !== false,
          free_turns: game.free_turns === true,
          releases: built?.releases ?? [],
          // The game's baseline bots, in the adapter's order, those that are built.
          baselines: (game.baselines ?? []).filter((name) => built?.baselines.includes(name)),
          analysis: built?.analysis === true,
        };
      }),
    );
  };

  /** `POST /api/analysis`: the program's request plus `game`. */
  const startAnalysis = async (body: unknown): Promise<Reply> => {
    if (typeof body !== 'object' || body === null || Array.isArray(body)) {
      throw new HttpError(400, 'invalid request body: the request must be a JSON object');
    }
    const { game, ...request } = body as Record<string, unknown>;
    if (typeof game !== 'string') {
      throw new HttpError(400, 'invalid request body: game must be a string');
    }
    const known = rules.call<{ id: string }[]>({ op: 'games' }).some((entry) => entry.id === game);
    if (!known) throw new HttpError(400, `unknown game ${JSON.stringify(game)}`);
    const manifest = await deps.wasm.manifest();
    if (manifest.games.find((entry) => entry.id === game)?.analysis !== true) {
      throw new HttpError(400, `the game ${JSON.stringify(game)} has no analysis`);
    }
    let module: WebAssembly.Module;
    try {
      module = await deps.wasm.analysis(game);
    } catch (error) {
      throw new HttpError(500, `cannot load the analysis program: ${messageOf(error)}`);
    }
    return json(200, { id: analyses.start(module, JSON.stringify(request)) });
  };

  /** Saves a record given as text. */
  const save = async (recordText: string): Promise<Reply> => {
    const { id, row } = ask<{ id: string; row: HistoryRow }>({
      op: 'check',
      record_text: recordText,
    });
    const games = await store();
    if ((await games.get(id)) !== null) return json(200, { id, duplicate: true });
    await games.put({ id, record_text: recordText, row });
    return json(200, { id, duplicate: false });
  };

  const stored = async (id: string): Promise<string> => {
    if (!validHistoryId(id)) throw new HttpError(400, 'invalid game id');
    const found = await (await store()).get(id);
    if (found === null) throw new HttpError(404, 'unknown game');
    return found.record_text;
  };

  const route = async (
    method: string,
    path: string,
    query: string,
    bodyText: string | undefined,
  ): Promise<Reply> => {
    const segments = path.split('/');
    const key = `${method} ${segments.length}`;
    const [first, id, action] = segments;
    switch (key) {
      case 'GET 1':
        if (first === 'games') return listGames();
        if (first === 'history') {
          const rows = (await (await store()).all()).map((game) => game.row);
          return json(200, ask({ op: 'filter', query, rows }));
        }
        break;
      case 'POST 1':
        if (first === 'sessions') return json(200, await sessions.create(parseBody(bodyText)));
        if (first === 'analysis') return startAnalysis(parseBody(bodyText));
        if (first === 'history') return save(bodyText ?? '');
        if (first === 'view') {
          return { status: 200, bodyText: askText({ op: 'view', record_text: bodyText ?? '' }) };
        }
        if (first === 'filter') {
          // The rows come in the body (they are not the saved games). The rules program reads
          // the query, then the body, as the server does: same filter, same refusals.
          return json(200, ask({ op: 'filter_body', query, body: bodyText ?? '' }));
        }
        break;
      case 'GET 2':
        if (first === 'sessions' && id !== undefined) return json(200, sessions.view(id));
        if (first === 'analysis' && id !== undefined) return json(200, analyses.read(id));
        if (first === 'history' && id !== undefined)
          return { status: 200, bodyText: await stored(id) };
        break;
      case 'DELETE 2':
        if (first === 'sessions' && id !== undefined) {
          sessions.remove(id);
          return json(200, { deleted: true });
        }
        if (first === 'analysis' && id !== undefined) {
          analyses.remove(id);
          return json(200, { deleted: true });
        }
        if (first === 'history' && id !== undefined) {
          if (!validHistoryId(id)) throw new HttpError(400, 'invalid game id');
          if (!(await (await store()).delete(id))) throw new HttpError(404, 'unknown game');
          return { status: 204, bodyText: '' };
        }
        break;
      case 'POST 3':
        if (first === 'sessions' && id !== undefined) {
          if (action === 'move') {
            const body = parseBody(bodyText);
            return json(
              200,
              sessions.move(
                id,
                index(body, 'seat'),
                optionalIndex(body, 'index'),
                optionalText(body, 'answer'),
              ),
            );
          }
          if (action === 'preview') {
            const body = parseBody(bodyText);
            return json(200, sessions.preview(id, index(body, 'seat'), text(body, 'answer')));
          }
          if (action === 'takeback') {
            return json(200, sessions.takeback(id, index(parseBody(bodyText), 'turns')));
          }
          if (action === 'end') {
            const body = parseBody(bodyText);
            const reason = field(body, 'reason');
            return json(
              200,
              sessions.end(id, index(body, 'seat'), typeof reason === 'string' ? reason : ''),
            );
          }
          if (action === 'save') return save(sessions.record(id));
        }
        break;
      case 'GET 3':
        if (first === 'sessions' && id !== undefined && action === 'record') {
          return { status: 200, bodyText: sessions.record(id) };
        }
        if (first === 'history' && id !== undefined && action === 'view') {
          return { status: 200, bodyText: askText({ op: 'view', record_text: await stored(id) }) };
        }
        break;
    }
    return known(segments)
      ? errorReply(405, 'method not allowed')
      : errorReply(404, 'unknown route');
  };

  return {
    sessions,
    analyses,
    async handle(method, fullPath, bodyText) {
      try {
        const [path = '', query = ''] = splitOnce(fullPath, '?');
        if (!path.startsWith('/api/')) return errorReply(404, 'unknown route');
        try {
          await rules.ready();
        } catch (error) {
          throw new HttpError(
            500,
            // How to build the files is for whoever develops the page, not for its visitors.
            `cannot load the rules program: ${messageOf(error)}${
              import.meta.env.DEV ? ` (${MISSING_FILES})` : ''
            }`,
          );
        }
        return await route(
          method === 'HEAD' ? 'GET' : method,
          path.slice('/api/'.length),
          query,
          bodyText,
        );
      } catch (error) {
        if (error instanceof HttpError) return errorReply(error.status, error.message);
        return errorReply(500, messageOf(error));
      }
    },
  };
}

function splitOnce(text: string, separator: string): [string, string] {
  const at = text.indexOf(separator);
  return at < 0 ? [text, ''] : [text.slice(0, at), text.slice(at + separator.length)];
}

/** Whether the path is a route of the API, whatever the method. */
function known(segments: string[]): boolean {
  const [first, , action] = segments;
  switch (segments.length) {
    case 1:
      return (
        first === 'games' ||
        first === 'history' ||
        first === 'view' ||
        first === 'filter' ||
        first === 'sessions' ||
        first === 'analysis'
      );
    case 2:
      return first === 'sessions' || first === 'history' || first === 'analysis';
    case 3:
      return (
        (first === 'sessions' &&
          ['move', 'preview', 'takeback', 'end', 'record', 'save'].includes(action ?? '')) ||
        (first === 'history' && action === 'view')
      );
    default:
      return false;
  }
}
