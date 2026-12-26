import { useEffect, useState } from 'react';
import { ApiError, getHistoryView, postViewText, type RecordView } from './api';
import { arenaRecordText } from './arena';
import { recallFile } from './loadedFiles';
import { analysisOfRecord, type AnalysisModel } from './analysis';

export interface ReplayState {
  /** Null while loading, or when it failed. */
  model: AnalysisModel | null;
  /** Why the game cannot be shown. */
  error: string | null;
}

interface Loaded extends ReplayState {
  key: string;
}

function failure(error: unknown): string {
  return error instanceof ApiError ? error.message : String(error);
}

/**
 * Fetches the view of a saved game, of an arena game or of a file kept in the page, once. An arena
 * game's record is fetched from the published site and checked by the rules (`POST /api/view`),
 * sent as the text it was published in.
 */
async function loadView(kind: AnalysisModel['kind'], id: string): Promise<AnalysisModel> {
  if (kind === 'saved') {
    return analysisOfRecord(await getHistoryView(id), { kind: 'saved', id });
  }
  if (kind === 'arena') {
    return analysisOfRecord(await postViewText(await arenaRecordText(id)), { kind: 'arena', id });
  }
  const file = recallFile(id);
  if (file === null) {
    throw new Error('This file is no longer loaded. Load it again from the history page.');
  }
  const view: RecordView = await postViewText(file.text);
  return analysisOfRecord(view, { kind: 'file', id, name: file.name });
}

/** A saved game, an arena game or a file as one model, loaded once. */
export function useReplay(kind: AnalysisModel['kind'], id: string): ReplayState {
  const [loaded, setLoaded] = useState<Loaded | null>(null);
  const key = `${kind}/${id}`;

  useEffect(() => {
    let live = true;
    loadView(kind, id).then(
      (model) => {
        if (live) setLoaded({ key, model, error: null });
      },
      (error: unknown) => {
        if (live) setLoaded({ key, model: null, error: failure(error) });
      },
    );
    return () => {
      live = false;
    };
  }, [kind, id, key]);

  if (loaded === null || loaded.key !== key) return { model: null, error: null };
  return { model: loaded.model, error: loaded.error };
}
