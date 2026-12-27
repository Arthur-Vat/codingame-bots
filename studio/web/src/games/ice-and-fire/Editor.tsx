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
import { loadDraft, saveDraft } from '../../kept';
import { CheckIcon, CloseIcon, TakebackIcon, TrashIcon } from '../../Icons';
import { isTextEntry } from '../../play';
import { TurnDraftContext } from '../../turnDraft';
import type { EditProps } from './EditLayer';
import { focusMap, focusOption, inPicker, onPickerKey, optionName } from './focus';
import { CoinIcon } from './icons';
import { useShownTheme } from './shownTheme';
import { pieceName, pieceUrl } from './themes';
import {
  acceptedAnswer,
  answerOf,
  asPreviewReply,
  choicesOf,
  createSequencer,
  debtDeaths,
  debtWarning,
  destinationsOf,
  noActionNote,
  opponentNews,
  replacedBy,
  UPKEEP,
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
  type Choices,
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
  /** The turn has been ended, and the game has not moved on yet. */
  sending: boolean;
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
  /** End turn was pressed without any action to send: it asks for a second press. */
  sure: boolean;
  /** Why the last cell pressed offers nothing; empty otherwise. */
  note: string;
}

const Ctx = createContext<Editor | null>(null);

/** The editor of the turn being edited, or null when there is none. */
export function useEditor(): Editor | null {
  return useContext(Ctx);
}

/**
 * What to draw for the position `given`: the turn being written there, with the editor's props while
 * it takes input. A turn just ended stays drawn until the game has moved on, so that its actions do
 * not vanish for the time of the answer.
 */
export function useShown(
  given: unknown,
  interactive: boolean,
): { frame: IceAndFireFrame | null; edit?: EditProps } {
  const editor = useEditor();
  const frame = asIceAndFireFrame(given);
  if (editor === null) return { frame };
  if (interactive && editor.editable) return { frame: editor.shown, edit: editor.edit };
  // The page gives the turn's start as a copy, with its last action's marks (steps.ts): it is told
  // by whose turn it is. Looking back meanwhile shows an older position.
  const { start } = editor;
  const atStart = frame?.turn === start.turn && frame.to_move === start.to_move;
  return { frame: editor.sending && atStart ? editor.shown : frame };
}

/** How long End turn asks for a second press before it takes the question back. */
const SURE_MS = 4000;
/** A press that follows the question sooner is the end of a double click, not an answer. */
const SURE_FROM_MS = 250;

export function FreeTurn(props: FreeTurnProps) {
  const { sessionId, editable, keys, botThinking, onSend, children } = props;
  const parsed = asIceAndFireFrame(props.frame);
  const seat: 0 | 1 = props.seat === 1 ? 1 : 0;
  const ready = sessionId !== null && parsed !== null && (props.seat === 0 || props.seat === 1);
  const start = parsed ?? emptyFrame();
  const turnId = `${sessionId ?? ''}:${props.turnKey}:${seat}`;

  // The turn whose answer is on its way.
  const [sent, setSent] = useState<string | null>(null);

  // The turn starts with what was written of it before the page was left.
  const drafted = () =>
    loadDraft(sessionId ?? '', props.turnKey).reduce(
      (all, text) => listReducer(all, { type: 'add', text }),
      emptyList(),
    );
  const [list, setList] = useState<TurnList>(drafted);
  const [selected, setSelected] = useState<number | null>(null);
  const [pickerAt, setPickerAt] = useState<Point | null>(null);
  const [note, setNote] = useState('');
  const [cursor, setCursor] = useState<Point>([0, 0]);
  const [hover, setHover] = useState<Point | null>(null);
  const [preview, setPreview] = useState<{ answer: string; reply: PreviewReply } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [asked, setAsked] = useState('');
  // End turn was pressed without any action to send: the next press sends the empty turn.
  const [sure, setSure] = useState(false);
  const sureSince = useRef(0);
  const [pinned, setPinned] = useState<number | null>(null);
  const [pointed, setPointed] = useState<number | null>(null);
  // A new turn starts with an empty list (adjusted while rendering, once per turn).
  const [seenTurn, setSeenTurn] = useState(turnId);
  if (seenTurn !== turnId) {
    setSeenTurn(turnId);
    setList(drafted());
    setSelected(null);
    setPickerAt(null);
    setNote('');
    setSure(false);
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

  /** Asks the preview of an answer; an empty one too, for what can be done. */
  const ask = (answer: string) => {
    if (answer === '') sequencer.cancel();
    setAsked(answer);
    sequencer.ask(answer);
  };

  // The turn starts with the preview of its list, empty or taken up again: it says what can be
  // done.
  const askStart = useRef(() => {});
  useEffect(() => {
    askStart.current = () => ask(answerOf(list.entries));
  });
  const started = ready && editable;
  useEffect(() => {
    if (started) askStart.current();
  }, [started, turnId]);

  const answer = answerOf(list.entries);
  const current = preview !== null && preview.answer === answer ? preview.reply : null;
  const previewFrame = preview === null ? null : asIceAndFireFrame(preview.reply.frame);
  const shown = answer === '' || previewFrame === null ? start : previewFrame;
  const gold = shown.gold[seat];
  const choices = useMemo<Choices | null>(() => choicesOf(current), [current]);
  const movable = useMemo(
    () => movableUnits(start, seat, list.entries, current),
    [start, seat, list, current],
  );
  const reasons = useMemo(
    () => reasonsByCell(list.entries, current, previewFrame),
    [list, current, previewFrame],
  );

  // Asked again when the preview answers: a cell pressed before may turn out to offer nothing.
  const nothingThere = useMemo(
    () => (pickerAt === null ? null : noActionNote(shown, seat, pickerAt, choices)),
    [shown, seat, pickerAt, choices],
  );
  const picker = useMemo(
    () =>
      pickerAt === null || nothingThere !== null
        ? null
        : pickerFor(shown, seat, pickerAt, gold, choices),
    [shown, seat, pickerAt, gold, choices, nothingThere],
  );

  /** Closes the picker; a key pressed on one of its buttons leaves the focus to the map. */
  const closePicker = () => {
    if (inPicker()) focusMap();
    setPickerAt(null);
  };

  const act = (action: ListAction) => {
    closePicker();
    const next = listReducer(
      list,
      action.type === 'add'
        ? { ...action, refused: replacedBy(action.text, list.entries, current) }
        : action,
    );
    setList(next);
    setNote('');
    setSure(false);
    setPinned(null);
    setPointed(null);
    const answer = answerOf(next.entries);
    if (answer === '') {
      // The turn's start is drawn: the preview asked here only says what can be done.
      setPreview(null);
      setError(null);
    }
    ask(answer);
  };

  // The keyboard goes to a picker it opened, once it is drawn.
  const toPicker = useRef(false);
  useEffect(() => {
    if (picker === null || !toPicker.current) return;
    toPicker.current = false;
    focusOption();
  }, [picker]);
  // A late preview closes a picker that offers nothing: the map has the focus of its buttons back.
  useEffect(() => {
    if (nothingThere !== null && document.activeElement === document.body) focusMap();
  }, [nothingThere]);

  const onCell = (cell: Point, keyboard = false) => {
    if (!editable) return;
    const [x, y] = cell;
    const unit = shown.units.find((u) => u.x === x && u.y === y) ?? null;
    setNote('');
    setSure(false);
    if (selected !== null) {
      // A void cell is no target: the unit stays selected.
      if (shown.void[y]?.[x] !== false) return;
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
      setPickerAt(null);
      if (movable.has(unit.id)) setSelected(unit.id);
      // Not while the list is checked: a move refused gives the unit its own back.
      else if (asked === '')
        setNote(`Nothing to do at (${x}, ${y}): this unit has no move left this turn.`);
      return;
    }
    const nothing = noActionNote(shown, seat, cell, choices);
    setNote(nothing ?? '');
    setPickerAt(nothing === null ? cell : null);
    toPicker.current = keyboard;
  };

  const pick = (option: PickerOption) => {
    if (!editable || option.disabled) return;
    act({ type: 'add', text: option.command });
  };

  // Once another turn of the game takes input, the focus goes to the board: after End turn, and
  // where it would be lost, the button pressed being gone or disabled (Take back).
  const ended = useRef(false);
  const focused = useRef({ sessionId, turnId });
  useEffect(() => {
    if (!editable || focused.current.turnId === turnId) return;
    const same = focused.current.sessionId === sessionId;
    focused.current = { sessionId, turnId };
    const after = ended.current;
    ended.current = false;
    if (!same && document.activeElement?.matches('[data-testid="board-slot"]') !== true) return;
    const at = document.activeElement;
    // The board around the map, which Start gave the focus to before the turn could be written.
    const around = at?.matches('[data-testid="board-slot"]') === true;
    const lost = at === null || at === document.body || at.matches(':disabled');
    if (lost || around || (after && at.closest('.turn-panel, .iaf') !== null)) focusMap();
  }, [editable, sessionId, turnId]);

  const end = () => {
    if (!editable) return;
    const accepted = acceptedAnswer(list.entries, current);
    if (accepted === null) return;
    // A turn without actions takes a second press.
    if (accepted.answer === '' && !sure) {
      closePicker();
      setSelected(null);
      setNote('');
      setSure(true);
      sureSince.current = performance.now();
      return;
    }
    if (accepted.answer === '' && performance.now() - sureSince.current < SURE_FROM_MS) return;
    setSure(false);
    ended.current = true;
    setSent(turnId);
    void onSend(seat, accepted.answer).finally(() => setSent(null));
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
      if (picker !== null || selected !== null || sure) event.preventDefault();
      closePicker();
      setSelected(null);
      setSure(false);
    } else if (
      (event.key === 'z' && (event.ctrlKey || event.metaKey)) ||
      (event.key === 'Backspace' && !event.ctrlKey && !event.metaKey)
    ) {
      event.preventDefault();
      act({ type: 'undo' });
    } else if (
      event.key === 'Enter' &&
      !event.repeat &&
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

  // The question does not wait for ever, as for a resignation.
  useEffect(() => {
    if (!sure) return;
    const timer = setTimeout(() => setSure(false), SURE_MS);
    return () => clearTimeout(timer);
  }, [sure]);

  const marked = pointed ?? pinned;
  const markedText = list.entries.find((entry) => entry.key === marked)?.text;
  const edit: EditProps = {
    start,
    seat,
    selected,
    movable,
    cursor,
    hover,
    targets: choices === null ? undefined : destinationsOf(choices, selected),
    pending: asked !== '',
    picker,
    marked: markedText === undefined ? null : targetOf(markedText),
    reasons,
    onCell: (cell, keyboard) => {
      setCursor(cell);
      onCell(cell, keyboard);
    },
    onHover: setHover,
    onCursor: setCursor,
    onGrab: (id) => {
      closePicker();
      setNote('');
      setSure(false);
      setSelected(id);
    },
    onDrop: (id, cell) => {
      setCursor(cell);
      setSelected(null);
      act({ type: 'add', text: moveCommand(id, cell) });
    },
    onMiss: ([x, y]) => setNote(`This unit cannot go to (${x}, ${y}): drop it on a bright cell.`),
    onPick: pick,
    onClosePicker: closePicker,
  };

  const editor: Editor = {
    seat,
    start,
    shown,
    editable,
    sending: sent === turnId,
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
    sure,
    note: note === '' ? (nothingThere ?? '') : note,
  };

  // What the opponent did, said once when it is this seat's turn again.
  const [news, setNews] = useState({ turn: '', text: '' });
  if (ready && news.turn !== turnId) setNews({ turn: turnId, text: opponentNews(start, seat) });

  // The list, or a list just cleared, is what Take back undoes first. Not while it is out of sight,
  // behind an older position: Take back then waits.
  const written = ready && (list.entries.length > 0 || list.cleared !== undefined);
  const draft = {
    canUndo: written && editable,
    held: written && !editable,
    name: list.entries.length > 0 ? 'Undo the last action' : 'Bring back the actions cleared',
    undo: () => act({ type: 'undo' }),
  };
  const offered = picker?.options.filter((option) => !option.disabled).map((o) => o.label) ?? [];
  return (
    <Ctx.Provider value={ready ? editor : null}>
      <TurnDraftContext.Provider value={draft}>{children}</TurnDraftContext.Provider>
      <div className="visually-hidden announce" role="status" data-testid="turn-news">
        {news.text}
      </div>
      <div className="visually-hidden announce" role="status" data-testid="picker-news">
        {ready && editable && picker !== null
          ? `Actions at ${picker.at[0]}, ${picker.at[1]}: ${offered.join(', ') || 'none'}.`
          : ''}
      </div>
    </Ctx.Provider>
  );
}

/** One line of help under the turn's actions: what to do next. */
function guideOf(editor: Editor): string {
  if (editor.sure) {
    return editor.list.entries.length === 0
      ? 'Nothing is played: press End turn again to pass.'
      : 'Every action was refused: press End turn again to pass.';
  }
  if (editor.note !== '') return editor.note;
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
  if (editor.sure || edit.picker !== null || edit.selected !== null || editor.note !== '') {
    return '';
  }
  const refused = list.entries.flatMap((entry, index) => {
    const verdict = verdictAt(list.entries, verdicts, index);
    return verdict === null || verdict.ok ? [] : [{ entry, reason: verdict.reason }];
  });
  const said = refused.find(({ entry }) => entry.key === pinned) ?? refused.at(-1);
  return said === undefined
    ? ''
    : `${labelOf(said.entry.text, editor.start)} is left out: ${explainReason(shown, said.entry.text, said.reason)}`;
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
  const debt = debtWarning(shown, seat);
  const died = debtDeaths(start, seat);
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
      {/* Above all that comes and goes, so that End turn does not move. */}
      <div className="row">
        <button
          type="button"
          className="btn primary"
          disabled={accepted === null}
          onClick={(event) => {
            // The second click of a double click never answers the question.
            if (!(editor.sure && event.detail > 1)) editor.end();
          }}
          onKeyDown={(event) => {
            // Enter kept down presses a button again and again.
            if (event.repeat && event.key === 'Enter') event.preventDefault();
          }}
        >
          End turn
          {editor.sure && <small>with no action?</small>}
        </button>
        <button
          type="button"
          className="btn undo"
          disabled={list.entries.length === 0 && list.cleared === undefined}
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
      {debt !== null && (
        <p className="debt" role="alert">
          {debt}
        </p>
      )}
      {list.entries.length === 0 && died !== null && (
        <p className="debt" role="status">
          {died}
        </p>
      )}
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
    </section>
  );
}

/** The turn's actions in order: each with its piece, its cell, its verdict and a button to remove it. Pointing at one, or pressing it, marks its cell on the map. */
function ActionList({ editor }: { editor: Editor }) {
  const { list, verdicts, shown, seat, start, pinned, pin, point } = editor;
  const { pieces } = useShownTheme();
  const box = useRef<HTMLOListElement>(null);
  const count = list.entries.length;
  // The newest action is in view: it is the last of the list, or of the row of chips. It stays so
  // when the list's room changes (a line about a refusal, a cell's choices).
  useEffect(() => {
    const element = box.current;
    if (element === null) return;
    const toEnd = () => {
      element.scrollLeft = element.scrollWidth;
      element.scrollTop = element.scrollHeight;
    };
    toEnd();
    const watch = new ResizeObserver(toEnd);
    watch.observe(element);
    return () => watch.disconnect();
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
              <span className="long">{labelOf(entry.text, start)}</span>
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
              aria-label={`Delete ${labelOf(entry.text, start)}`}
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
  const { pieces } = useShownTheme();
  const [x, y] = picker.at;
  return (
    <div
      className="picker-row"
      role="group"
      aria-label={`Actions at ${x}, ${y}`}
      onKeyDown={(event) => onPickerKey(event, edit.onClosePicker)}
    >
      {picker.options.map((option) => (
        <button
          key={option.command}
          type="button"
          className="btn pick"
          disabled={option.disabled}
          aria-label={optionName(option, x, y)}
          onClick={() => edit.onPick(option)}
        >
          <img src={pieceUrl(pieces, pieceName(option.piece, seat))} alt="" />
          {levelOf(option) !== null && <span className="level">L{levelOf(option)}</span>}
          <span className="cost">
            <CoinIcon />
            {option.cost}
          </span>
          <span className="upkeep">{option.why ?? upkeepOf(option)}</span>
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

/** The level a training adds, else null. */
function levelOf(option: PickerOption): 1 | 2 | 3 | null {
  const level = Number(option.piece.slice('unit-'.length));
  return level === 1 || level === 2 || level === 3 ? level : null;
}

/** A training's upkeep in a few characters: "−20/turn". */
function upkeepOf(option: PickerOption): string {
  const level = levelOf(option);
  return level === null ? '' : `\u2212${UPKEEP[level]}/turn`;
}
