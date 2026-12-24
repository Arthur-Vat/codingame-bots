/* A turn being written, for a game with free turns: what Take back undoes before it takes back a
   played turn. A game without a draft provides none. */

import { createContext } from 'react';

export interface TurnDraft {
  canUndo: boolean;
  undo: () => void;
}

export const TurnDraftContext = createContext<TurnDraft | null>(null);
