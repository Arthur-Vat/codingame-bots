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
import { loadDraft, saveDraft } from '../../kept';
import { CheckIcon, CloseIcon, TakebackIcon, TrashIcon } from '../../Icons';
import { isTextEntry } from '../../play';
import type { EditProps } from './Board';
import { CoinIcon } from './icons';
import { pieceName, pieceThemeOf, pieceUrl } from './themes';
import {
  acceptedAnswer,
  answerOf,
  asPreviewReply,
  createSequencer,
  emptyList,
  labelOf,
  listReducer,
  moveCommand,
  movableUnits,
  pickerFor,
  explainReason,
  pieceOf,
  reasonsByCell,
  shortLabelOf,
  targetOf,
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
  /** The action pressed in the list, by its key: its cell stays marked on the map. */
  pinned: number | null;
  pin: (key: number | null) => void;
  /** Marks the cell of the action under the mouse, while it is there. */
  point: (key: number | null) => void;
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

  // The turn starts with what was written of it before the page was left.
  const drafted = () =>
    loadDraft(sessionId ?? '', props.turnKey).reduce(
      (all, text) => listReducer(all, { type: 'add', text }),
      emptyList(),
    );
  const [list, setList] = useState<TurnList>(drafted);
  const [selected, setSelected] = useState<number | null>(null);
  const [picker, setPicker] = useState<Picker | null>(null);
  const [cursor, setCursor] = useState<Point>([0, 0]);
  const [hover, setHover] = useState<Point | null>(null);
  const [preview, setPreview] = useState<{ answer: string; reply: PreviewReply } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [asked, setAsked] = useState('');
  const [pinned, setPinned] = useState<number | null>(null);
  const [pointed, setPointed] = useState<number | null>(null);
  // A new turn starts with an empty list (adjusted while rendering, once per turn).
  const [seenTurn, setSeenTurn] = useState(turnId);
  if (seenTurn !== turnId) {
    setSeenTurn(turnId);
    setList(drafted());
    setSelected(null);
    setPicker(null);
    setCursor(seat === 0 ? [0, 0] : [SIZE - 1, SIZE - 1]);
    setHover(null);
    setPreview(null);
    setError(null);
    setAsked('');
    setPinned(null);
    setPointed(null);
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
  useEffect(() => {
    if (sessionId === null) return;
    const texts = list.entries.map((entry) => entry.text);
    saveDraft(sessionId, props.turnKey, texts);
  }, [sessionId, props.turnKey, list]);
  // A list taken up again is previewed as soon as the turn takes input.
  useEffect(() => {
    const unchecked = answerOf(list.entries);
    if (editable && unchecked !== '' && preview === null) sequencer.ask(unchecked);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- only when the turn opens
  }, [sequencer, turnId, editable]);

  const act = (action: ListAction) => {
    const next = listReducer(list, action);
    setList(next);
    setPicker(null);
    setPinned(null);
    setPointed(null);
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

  const marked = pointed ?? pinned;
  const markedText = list.entries.find((entry) => entry.key === marked)?.text;
  const edit: EditProps = {
    start,
    seat,
    selected,
    movable,
    cursor,
    hover,
    picker,
    marked: markedText === undefined ? null : targetOf(markedText),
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
    pinned,
    pin: setPinned,
    point: setPointed,
    edit,
    act,
    end,
  };
  return <Ctx.Provider value={ready ? editor : null}>{children}</Ctx.Provider>;
}

/** One line of help under the turn's actions: what to do next. */
function guideOf(editor: Editor): string {
  if (editor.edit.picker !== null) return '';
  if (editor.edit.selected !== null) return 'Pick the cell to move it to.';
  return editor.list.entries.length === 0
    ? 'Pick one of your units to move it, or a cell to train or build there.'
    : '';
}

/**
 * Why an action was refused, for a phone, whose chips have no room for it: the action pressed, else
 * the last refused one. Empty when there is none, or while a cell's choices take the room.
 */
function refusalOf(editor: Editor): string {
  const { list, verdicts, shown, edit, pinned } = editor;
  if (edit.picker !== null || edit.selected !== null) return '';
  const refused = list.entries.flatMap((entry, index) => {
    const verdict = verdictAt(list.entries, verdicts, index);
    return verdict === null || verdict.ok ? [] : [{ entry, reason: verdict.reason }];
  });
  const said = refused.find(({ entry }) => entry.key === pinned) ?? refused.at(-1);
  return said === undefined
    ? ''
    : `${labelOf(said.entry.text)} is left out: ${explainReason(shown, said.entry.text, said.reason)}`;
}

/**
 * The panel of the turn: the list with its verdicts, the money after it, and the buttons. On a
 * phone the actions are a row of chips under the map, with the choices of a cell under them, and
 * End turn is in the bar at the bottom (app.css).
 */
export function TurnPanel() {
  const editor = useEditor();
  if (editor === null || !editor.editable) return null;
  const { list, verdicts, shown, seat, start, edit } = editor;
  const accepted = acceptedAnswer(list.entries, verdicts);
  return (
    <section className="panel turn-panel" aria-label="Your turn">
      <h3>Your turn as {seatName(seat)}</h3>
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
      {list.entries.length > 0 && <ActionList editor={editor} />}
      {editor.error !== null && (
        <p className="reason" role="alert">
          {editor.error}
        </p>
      )}
      {edit.picker !== null && <PickerRow picker={edit.picker} seat={seat} edit={edit} />}
      {/* Always there, so that a screen reader hears its text change. */}
      <p className="guide" aria-live="polite">
        {guideOf(editor)}
      </p>
      <p className="guide refusal" aria-hidden="true">
        {refusalOf(editor)}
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
          className="btn undo"
          disabled={list.entries.length === 0}
          onClick={() => editor.act({ type: 'undo' })}
        >
          <TakebackIcon />
          <span>Undo</span>
        </button>
        <button
          type="button"
          className="btn clear"
          disabled={list.entries.length === 0}
          onClick={() => editor.act({ type: 'clear' })}
        >
          <TrashIcon />
          <span>Clear</span>
        </button>
      </div>
    </section>
  );
}

/** The turn's actions in order: each with its piece, its cell, its verdict and a button to remove it. Pointing at one, or pressing it, marks its cell on the map. */
function ActionList({ editor }: { editor: Editor }) {
  const { list, verdicts, shown, seat, start, pinned, pin, point } = editor;
  const pieces = pieceThemeOf(useGameTheme('ice-and-fire').pieces).id;
  const box = useRef<HTMLOListElement>(null);
  const count = list.entries.length;
  // The newest action is in view: it is the last of the list, or of the row of chips.
  useEffect(() => {
    const element = box.current;
    if (element === null) return;
    element.scrollLeft = element.scrollWidth;
    element.scrollTop = element.scrollHeight;
  }, [count]);
  return (
    <ol ref={box} className="turn-list" aria-label="Actions of this turn">
      {list.entries.map((entry, index) => {
        const verdict = verdictAt(list.entries, verdicts, index);
        const piece = pieceOf(entry.text, start);
        const state = verdict === null ? 'checking' : verdict.ok ? 'accepted' : 'refused';
        return (
          <li key={entry.key} className={state}>
            <button
              type="button"
              className="what"
              title={entry.text}
              aria-pressed={pinned === entry.key}
              onClick={() => pin(pinned === entry.key ? null : entry.key)}
              onPointerEnter={(event) => event.pointerType === 'mouse' && point(entry.key)}
              onPointerLeave={(event) => event.pointerType === 'mouse' && point(null)}
            >
              {piece !== null && <img src={pieceUrl(pieces, pieceName(piece, seat))} alt="" />}
              <span className="long">{labelOf(entry.text)}</span>
              <span className="short" aria-hidden="true">
                {shortLabelOf(entry.text, start)}
              </span>
              {verdict !== null && (
                <span className={verdict.ok ? 'ok' : 'bad'} role="img" aria-label={state}>
                  {verdict.ok ? <CheckIcon /> : <CloseIcon />}
                </span>
              )}
            </button>
            <button
              type="button"
              className="drop"
              aria-label={`Delete ${labelOf(entry.text)}`}
              onClick={() => editor.act({ type: 'delete', key: entry.key })}
            >
              <CloseIcon />
            </button>
            {verdict !== null && !verdict.ok && (
              <span className="reason">{explainReason(shown, entry.text, verdict.reason)}</span>
            )}
          </li>
        );
      })}
    </ol>
  );
}

/**
 * The picker as a row of pieces under the map, for a phone, where the one beside the cell would
 * cover the map: each button shows the piece it adds and its cost.
 */
function PickerRow({ picker, seat, edit }: { picker: Picker; seat: 0 | 1; edit: EditProps }) {
  const pieces = pieceThemeOf(useGameTheme('ice-and-fire').pieces).id;
  const [x, y] = picker.at;
  return (
    <div className="picker-row" role="group" aria-label={`Actions at ${x}, ${y}`}>
      {picker.options.map((option) => (
        <button
          key={option.command}
          type="button"
          className="btn pick"
          disabled={option.disabled}
          aria-label={`${option.label} at ${x}, ${y}: ${option.detail}`}
          onClick={() => edit.onPick(option)}
        >
          <img src={pieceUrl(pieces, pieceName(option.piece, seat))} alt="" />
          <span className="cost">
            <CoinIcon />
            {option.cost}
          </span>
        </button>
      ))}
      <button
        type="button"
        className="btn close"
        aria-label="Close the actions"
        onClick={edit.onClosePicker}
      >
        <CloseIcon />
      </button>
    </div>
  );
}
