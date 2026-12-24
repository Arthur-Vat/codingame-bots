/* The choices last made in a game's setup menu, kept in this browser (`studio.setup.<game>`).
   Anything missing or unreadable is left to the menu's defaults. */

import { isObject } from './kept';
import { INCREMENTS, MINUTES, MODES, THINK_MS, type Mode, type Side } from './setup';

export interface SetupChoices {
  mode?: Mode;
  release?: string;
  xRelease?: string;
  oRelease?: string;
  thinkIndex?: number;
  botsThinkIndex?: number;
  friendClock?: { minutes: number; increment: number };
  computerClock?: { minutes: number; increment: number };
  side?: Side;
}

const index = (value: unknown, of: readonly unknown[]): number | undefined =>
  Number.isInteger(value) && of[value as number] !== undefined ? (value as number) : undefined;

function clock(value: unknown): SetupChoices['friendClock'] {
  if (!isObject(value)) return undefined;
  const minutes = index(value.minutes, MINUTES);
  const increment = index(value.increment, INCREMENTS);
  return minutes === undefined || increment === undefined ? undefined : { minutes, increment };
}

/** The remembered choices; a bot that is not in `bots` any more is left out. */
export function loadSetup(game: string, bots: readonly string[] = []): SetupChoices {
  try {
    const kept: unknown = JSON.parse(localStorage.getItem(`studio.setup.${game}`) ?? 'null');
    if (!isObject(kept)) return {};
    const bot = (value: unknown) => bots.find((name) => name === value);
    return {
      mode: MODES.find((mode) => mode === kept.mode),
      release: bot(kept.release),
      xRelease: bot(kept.xRelease),
      oRelease: bot(kept.oRelease),
      thinkIndex: index(kept.thinkIndex, THINK_MS),
      botsThinkIndex: index(kept.botsThinkIndex, THINK_MS),
      friendClock: clock(kept.friendClock),
      computerClock: clock(kept.computerClock),
      side: (['x', 'random', 'o'] as const).find((side) => side === kept.side),
    };
  } catch {
    return {};
  }
}

export function saveSetup(game: string, choices: SetupChoices): void {
  try {
    localStorage.setItem(`studio.setup.${game}`, JSON.stringify(choices));
  } catch {
    // The next menu opens with the defaults.
  }
}
