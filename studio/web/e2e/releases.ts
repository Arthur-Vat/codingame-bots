import { readdirSync } from 'node:fs';

/**
 * The releases of a game, newest first, from its folder in the repository: the tests follow a new
 * release without an edit. Their numbers have three digits, so the order of the names is the
 * order of the releases.
 */
export function releasesOf(game: string): string[] {
  const names = readdirSync(new URL(`../../../games/${game}/releases/`, import.meta.url))
    .filter((file) => file.endsWith('.rs'))
    .map((file) => file.slice(0, -'.rs'.length))
    .sort()
    .reverse();
  const strange = names.filter((name) => !new RegExp(`^${game}-v\\d{3}$`).test(name));
  if (names.length < 2 || strange.length > 0) {
    throw new Error(`unexpected releases of ${game}: ${names.join(', ')}`);
  }
  return names;
}
