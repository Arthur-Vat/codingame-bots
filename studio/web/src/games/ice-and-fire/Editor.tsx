/* The turn editor of A Code of Ice and Fire: the provider holds the turn's list of commands, the
   selection and the preview; the board (through the registry) and the turn panel read it. The
   rules are the server's: every verdict comes from `POST /api/sessions/{id}/preview`. */

import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { postPreview } from '../../api';
import { useGameTheme } from '../../gameThemes';
import { isTextEntry } from '../../play';
import type { EditProps } from './Board';
import { CoinIcon } from './icons';
import { pieceThemeOf, pieceUrl, sideName } from './themes';
import {
  acceptedAnswer,
  answerOf,
  asPreviewReply,
  createSequencer,
  describeCell,
  emptyList,
  labelOf,
  listReducer,
  moveCommand,
  movableUnits,
  pickerFor,
  explainReason,
  reasonsByCell,
  verdictAt,
  type ListAction,
  type Picker,
  type PickerOption,
  type PreviewReply,
  type TurnList,
} from './turn';
import {
  SIZE,
  asIceAndFireFrame,
  emptyFrame,
  seatName,
  signed,
  type IceAndFireFrame,
  type Point,
} from './view';

export interface FreeTurnProps {
  sessionId: string | null;
  /** The seat to answer now, when a human is to act (it names the turn together with `turnKey`). */
  seat: number | null;
  /** The latest frame: the position at the start of the turn. */
  frame: unknown;
  /** Names the turn: the list starts empty when it changes. */
  turnKey: string;
  /** The editor takes input: the human's turn, the latest frame, nothing in flight. */
  editable: boolean;
  /** The page is shown with no dialog: its keys work. */
  keys: boolean;
  /** The bot is thinking. */
  botThinking: boolean;
  /** Sends the answer for the seat. */
  onSend: (seat: number, answer: string) => Promise<void>;
  children: ReactNode;
}

interface Editor {
  seat: 0 | 1;
  start: IceAndFireFrame;
  /** The frame to draw: the preview's, else the start. */
  shown: IceAndFireFrame;
  editable: boolean;
  botThinking: boolean;
  list: TurnList;
  verdicts: PreviewReply | null;
  checking: boolean;
  error: string | null;
  hoverNote: string;
  edit: EditProps;
  act: (action: ListAction) => void;
  end: () => void;
}

const Ctx = createContext<Editor | null>(null);

/** The editor of the turn being edited, or null when there is none. */
export function useEditor(): Editor | null {
  return useContext(Ctx);
}

/** The editor's props for the board, when it takes input. */
export function useEditProps(): { frame: IceAndFireFrame; edit: EditProps } | null {
  const editor = useEditor();
  return editor !== null && editor.editable ? { frame: editor.shown, edit: editor.edit } : null;
}

export function FreeTurn(props: FreeTurnProps) {
  const { sessionId, editable, keys, botThinking, onSend, children } = props;
  const parsed = asIceAndFireFrame(props.frame);
  const seat: 0 | 1 = props.seat === 1 ? 1 : 0;
  const ready = sessionId !== null && parsed !== null && (props.seat === 0 || props.seat === 1);
  const start = parsed ?? emptyFrame();
  const turnId = `${sessionId ?? ''}:${props.turnKey}:${seat}`;

  const [list, setList] = useState<TurnList>(emptyList);
  const [selected, setSelected] = useState<number | null>(null);
  const [picker, setPicker] = useState<Picker | null>(null);
  const [cursor, setCursor] = useState<Point>([0, 0]);
  const [hover, setHover] = useState<Point | null>(null);
  const [preview, setPreview] = useState<{ answer: string; reply: PreviewReply } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [asked, setAsked] = useState('');
  // A new turn starts with an empty list (adjusted while rendering, once per turn).
  const [seenTurn, setSeenTurn] = useState(turnId);
  if (seenTurn !== turnId) {
    setSeenTurn(turnId);
    setList(emptyList());
    setSelected(null);
    setPicker(null);
    setCursor(seat === 0 ? [0, 0] : [SIZE - 1, SIZE - 1]);
    setHover(null);
    setPreview(null);
    setError(null);
    setAsked('');
  }

  const sequencer = useMemo(
    () =>
      createSequencer<PreviewReply>(
        async (answer) => {
          const reply = asPreviewReply(await postPreview(sessionId ?? '', seat, answer));
          if (reply === null) throw new Error('The preview answered with something unreadable.');
          return reply;
        },
        (answer, result) => {
          if ('value' in result) {
            setPreview({ answer, reply: result.value });
            setError(null);
          } else {
            // The last preview belongs to an older list: drop it, so that the board shows the
            // turn's start rather than commands no longer listed.
            setPreview(null);
            setError(result.error instanceof Error ? result.error.message : 'The preview failed.');
          }
          setAsked((current) => (current === answer ? '' : current));
        },
      ),
    [sessionId, seat],
  );
  // A new turn drops what is in flight.
  useEffect(() => () => sequencer.cancel(), [sequencer, turnId]);

  const act = (action: ListAction) => {
    const next = listReducer(list, action);
    setList(next);
    setPicker(null);
    const answer = answerOf(next.entries);
    if (answer === '') {
      sequencer.cancel();
      setPreview(null);
      setError(null);
      setAsked('');
    } else {
      setAsked(answer);
      sequencer.ask(answer);
    }
  };

  const answer = answerOf(list.entries);
  const current = preview !== null && preview.answer === answer ? preview.reply : null;
  const previewFrame = preview === null ? null : asIceAndFireFrame(preview.reply.frame);
  const shown = answer === '' || previewFrame === null ? start : previewFrame;
  const gold = shown.gold[seat];
  const movable = useMemo(
    () => movableUnits(start, seat, list.entries, current),
    [start, seat, list, current],
  );
  const reasons = useMemo(
    () => reasonsByCell(list.entries, current, previewFrame),
    [list, current, previewFrame],
  );

  const onCell = (cell: Point) => {
    if (!editable) return;
    const [x, y] = cell;
    const unit = shown.units.find((u) => u.x === x && u.y === y) ?? null;
    if (selected !== null) {
      const chosen = shown.units.find((u) => u.id === selected);
      setSelected(null);
      if (chosen === undefined || (chosen.x === x && chosen.y === y)) return;
      if (unit !== null && unit.owner === seat && movable.has(unit.id)) {
        setSelected(unit.id);
        return;
      }
      act({ type: 'add', text: moveCommand(selected, cell) });
      return;
    }
    if (unit !== null && unit.owner === seat) {
      setPicker(null);
      if (movable.has(unit.id)) setSelected(unit.id);
      return;
    }
    setPicker(pickerFor(shown, seat, cell, gold));
  };

  const pick = (option: PickerOption) => {
    if (!editable || option.disabled) return;
    act({ type: 'add', text: option.command });
  };

  const end = () => {
    if (!editable) return;
    const accepted = acceptedAnswer(list.entries, current);
    if (accepted === null) return;
    if (
      accepted.answer === '' &&
      !window.confirm(
        list.entries.length === 0
          ? 'End turn without any action?'
          : 'Every listed action was refused. End turn without any action?',
      )
    ) {
      return;
    }
    void onSend(seat, accepted.answer);
  };

  const key = (event: KeyboardEvent) => {
    if (!editable || !keys || event.defaultPrevented) return;
    const target = event.target;
    if (target instanceof HTMLElement && isTextEntry(target)) return;
    if (picker !== null && /^[123]$/.test(event.key)) {
      const option = picker.options.find((candidate) => candidate.key === event.key);
      if (option !== undefined && !event.ctrlKey && !event.metaKey && !event.altKey) {
        event.preventDefault();
        pick(option);
      }
      return;
    }
    if (event.key === 'Escape') {
      if (picker !== null || selected !== null) event.preventDefault();
      setPicker(null);
      setSelected(null);
    } else if (
      (event.key === 'z' && (event.ctrlKey || event.metaKey)) ||
      (event.key === 'Backspace' && !event.ctrlKey && !event.metaKey)
    ) {
      event.preventDefault();
      act({ type: 'undo' });
    } else if (
      event.key === 'Enter' &&
      !(target instanceof HTMLElement && ['BUTTON', 'A', 'SUMMARY'].includes(target.tagName))
    ) {
      event.preventDefault();
      end();
    }
  };
  const keyRef = useRef(key);
  useEffect(() => {
    keyRef.current = key;
  });
  useEffect(() => {
    const handler = (event: KeyboardEvent) => keyRef.current(event);
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, []);

  const edit: EditProps = {
    start,
    seat,
    selected,
    movable,
    cursor,
    hover,
    picker,
    reasons,
    onCell: (cell) => {
      setCursor(cell);
      onCell(cell);
    },
    onHover: setHover,
    onCursor: setCursor,
    onPick: pick,
    onClosePicker: () => setPicker(null),
  };

  const hoverNote = hover === null ? '' : describeCell(shown, hover, seat, movable, reasons);
  const editor: Editor = {
    seat,
    start,
    shown,
    editable,
    botThinking,
    list,
    verdicts: current,
    checking: asked !== '',
    error,
    hoverNote,
    edit,
    act,
    end,
  };
  return <Ctx.Provider value={ready ? editor : null}>{children}</Ctx.Provider>;
}

/** The panel of the turn: the list with its verdicts, the money after it, and the buttons. */
export function TurnPanel() {
  const editor = useEditor();
  if (editor === null || !editor.editable) return null;
  const { list, verdicts, shown, seat, start } = editor;
  const accepted = acceptedAnswer(list.entries, verdicts);
  const left = accepted?.left ?? 0;
  return (
    <section className="panel turn-panel" aria-label="Your turn">
      <h3>Your turn as {seatName(seat)}</h3>
      {editor.edit.picker !== null && (
        <PickerRow picker={editor.edit.picker} seat={seat} edit={editor.edit} />
      )}
      <div className="money" aria-live="polite">
        <span>
          Gold {start.gold[seat]}
          {list.entries.length > 0 && ` → ${shown.gold[seat]}`}
        </span>
        <span>
          Income {signed(start.income[seat])}
          {list.entries.length > 0 && ` → ${signed(shown.income[seat])}`}
        </span>
      </div>
      {list.entries.length === 0 ? (
        <p className="note">
          Click one of your units, then a cell to move it. Click any other cell to train or build.
        </p>
      ) : (
        <ol className="turn-list" aria-label="Actions of this turn">
          {list.entries.map((entry, index) => {
            const verdict = verdictAt(list.entries, verdicts, index);
            return (
              <li key={entry.key}>
                <span>
                  {labelOf(entry.text)}{' '}
                  {verdict === null ? (
                    <span className="note" title="Checking">
                      …
                    </span>
                  ) : verdict.ok ? (
                    <span className="ok" role="img" aria-label="accepted">
                      ✓
                    </span>
                  ) : (
                    <span className="bad" role="img" aria-label="refused">
                      ✗
                    </span>
                  )}
                </span>
                <button
                  type="button"
                  className="btn"
                  aria-label={`Delete ${labelOf(entry.text)}`}
                  onClick={() => editor.act({ type: 'delete', key: entry.key })}
                >
                  ×
                </button>
                <span className="cmd">{entry.text}</span>
                {verdict !== null && !verdict.ok && (
                  <span className="reason">{explainReason(shown, entry.text, verdict.reason)}</span>
                )}
              </li>
            );
          })}
        </ol>
      )}
      {editor.error !== null && (
        <p className="reason" role="alert">
          {editor.error}
        </p>
      )}
      {left > 0 && (
        <p className="note">
          {left === 1 ? '1 refused action is' : `${left} refused actions are`} left out when you end
          the turn.
        </p>
      )}
      <p className="note" aria-live="polite">
        {editor.hoverNote}
      </p>
      <div className="row">
        <button
          type="button"
          className="btn primary"
          disabled={accepted === null}
          onClick={editor.end}
        >
          End turn
        </button>
        <button
          type="button"
          className="btn"
          disabled={list.entries.length === 0}
          onClick={() => editor.act({ type: 'undo' })}
        >
          Undo
        </button>
        <button
          type="button"
          className="btn"
          disabled={list.entries.length === 0}
          onClick={() => editor.act({ type: 'clear' })}
        >
          Clear
        </button>
      </div>
      <p className="note keys">
        Keys: arrows and Enter on the board, 1 2 3 in the picker, Esc, Ctrl+Z, Enter ends the turn.
      </p>
    </section>
  );
}

/**
 * The picker as a row of pieces under the map, for a phone, where the one beside the cell would
 * cover the map: each button shows the piece it adds and its cost.
 */
function PickerRow({ picker, seat, edit }: { picker: Picker; seat: 0 | 1; edit: EditProps }) {
  const pieces = pieceThemeOf(useGameTheme('ice-and-fire').pieces).id;
  const [x, y] = picker.at;
  const side = sideName(seat);
  return (
    <div className="picker-row" role="group" aria-label={`Actions at ${x}, ${y}`}>
      {picker.options.map((option) => {
        const name = option.piece.startsWith('unit-')
          ? `unit-${side}-${option.piece.slice(5)}`
          : `${option.piece}-${side}`;
        return (
          <button
            key={option.command}
            type="button"
            className="btn pick"
            disabled={option.disabled}
            aria-label={`${option.label} at ${x}, ${y}: ${option.detail}`}
            onClick={() => edit.onPick(option)}
          >
            <img src={pieceUrl(pieces, name)} alt="" />
            <span className="cost">
              <CoinIcon />
              {option.cost}
            </span>
          </button>
        );
      })}
      <button
        type="button"
        className="btn close"
        aria-label="Close the actions"
        onClick={edit.onClosePicker}
      >
        ×
      </button>
    </div>
  );
}
