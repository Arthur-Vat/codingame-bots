import type { AnalysisModel } from './analysis';
import { getHistoryRecordText, getRecordText } from './api';
import { arenaRecordText } from './arena';
import { recallFile } from './loadedFiles';

/**
 * The text of the record to save or export, whatever the game came from: as the server or the page
 * has it, byte for byte (a number beyond 2^53, a seed, would change if it were parsed and written
 * again).
 */
export async function recordTextOf(model: AnalysisModel): Promise<string> {
  if (model.kind === 'saved') return getHistoryRecordText(model.id);
  if (model.kind === 'session') return getRecordText(model.id);
  if (model.kind === 'arena') return arenaRecordText(model.id);
  const file = recallFile(model.id);
  if (file === null) throw new Error('This file is no longer loaded.');
  return file.text;
}
