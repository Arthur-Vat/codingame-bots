/* The position a finished game was looked at, for the board it is opened on. It lives in the memory
   of the page only, as the tabs do. */

const positions = new Map<string, number>();

export function noteLookedAt(sessionId: string, position: number): void {
  positions.set(sessionId, position);
}

/** Where the game of a session was looked at, or 0, its start. */
export function lookedAt(sessionId: string): number {
  return positions.get(sessionId) ?? 0;
}
