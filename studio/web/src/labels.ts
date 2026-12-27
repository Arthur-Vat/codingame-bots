/* Words of the pages, as pure functions: a name cut in two, page titles. */

import type { Route } from './route';

/**
 * A name in two parts: the end, from the last "-" (it tells a release), is never cut when the room
 * is short; the start gives way.
 */
export function splitName(name: string): [string, string] {
  const at = name.lastIndexOf('-');
  return at > 0 ? [name.slice(0, at), name.slice(at)] : [name, ''];
}

/** The title of a page. */
export function pageTitle(route: Route, game: { name: string } | null): string {
  if (route.page === 'home') return 'studio';
  const parts = [game?.name ?? route.gameId, 'studio'];
  if (route.tab === 'history') parts.unshift('History');
  if (route.tab === 'analysis') parts.unshift('Replay');
  return parts.join(' · ');
}
