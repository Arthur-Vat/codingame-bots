/* The themes a board and its panel draw: the chosen ones once their drawings are loaded, else the
   ones drawn before, so that a theme that cannot be loaded (offline) breaks no picture. */

import { useEffect } from 'react';
import { useGameTheme } from '../../gameThemes';
import { useDrawings, type DrawingsState } from './drawings';
import { boardThemeOf, drawingsOf, pieceThemeOf } from './themes';

export interface ShownTheme {
  pieces: string;
  board: string;
  state: DrawingsState;
  /** The chosen themes are not there yet, and others drawn before are shown in their place. */
  old: boolean;
}

/* The last themes whose drawings were all there. */
let good: { pieces: string; board: string } | null = null;

export function useShownTheme(): ShownTheme {
  const chosen = useGameTheme('ice-and-fire');
  // The stored ids are looked up in the lists: an unknown one gives the default.
  const pieces = pieceThemeOf(chosen.pieces).id;
  const board = boardThemeOf(chosen.board).id;
  const state = useDrawings(drawingsOf(pieces, board));
  useEffect(() => {
    if (state === 'ready') good = { pieces, board };
  }, [state, pieces, board]);
  if (state === 'ready') return { pieces, board, state, old: false };
  return { ...(good ?? { pieces, board }), state, old: good !== null };
}
