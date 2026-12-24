import './board.css';
import { useState, type KeyboardEvent } from 'react';
import { CloseIcon } from '../../Icons';
import { focusOption, onPickerKey, optionName } from './focus';
import { useShownTheme } from './shownTheme';
import { splitMarks } from './steps';
import {
  boardThemeOf,
  groundName,
  groundUrl,
  mirrored,
  pieceName,
  pieceUrl,
  sideName,
} from './themes';
import {
  SIZE,
  answerText,
  arrow,
  boardLabel,
  doomNote,
  hatchPath,
  inactiveCells,
  isDoomed,
  kindName,
  seatName,
  signed,
  toMoveText,
  turnText,
  type Building,
  type IceAndFireFrame,
  type Level,
  type Marks,
  type Point,
  type Seat,
  type Unit,
} from './view';
import { changedCells, describeCell, type Picker, type PickerOption } from './turn';

export type { IceAndFireFrame } from './view';

/** What the turn editor adds to the board: the input and what it marks (see Editor.tsx). */
export interface EditProps {
  /** The turn's starting frame, to find the cells the commands took. */
  start: IceAndFireFrame;
  seat: Seat;
  /** The unit selected to move, if any. */
  selected: number | null;
  /** The units of the seat that can still move. */
  movable: ReadonlySet<number>;
  /** The keyboard's cell. */
  cursor: Point;
  /** The cell the pointer is on. */
  hover: Point | null;
  /** The cells the selected unit can move to. */
  targets?: readonly Point[];
  picker: Picker | null;
  /** The cell of the action pointed at in the turn's list. */
  marked?: Point | null;
  /** The reasons of rejected commands by cell key `x,y`. */
  reasons: ReadonlyMap<string, string>;
  onCell: (cell: Point, keyboard?: boolean) => void;
  onHover: (cell: Point | null) => void;
  onCursor: (cell: Point) => void;
  onPick: (option: PickerOption) => void;
  onClosePicker: () => void;
}

export interface BoardProps {
  frame: IceAndFireFrame;
  /** Accepted and ignored: the editor's input comes with `edit`. */
  interactive?: boolean;
  onAction?: (action: unknown) => void;
  /** The turn editor's input and marks; absent, the board only shows the position. */
  edit?: EditProps;
  showCoordinates: boolean;
  heat?: Map<string, number> | null;
  highlight?: [number, number] | null;
}

const INDEXES = Array.from({ length: SIZE }, (_, i) => i);
/** The room the coordinates take, left of and above the cells, in cell units; none when they are hidden, so that the cells take the whole map (a phone's width). */
const GUTTER = 0.9;
const gutterOf = (showCoordinates: boolean) => (showCoordinates ? GUTTER : 0);
const SEATS: Seat[] = [0, 1];

const side = (seat: Seat): 'r' | 'b' => (seat === 0 ? 'r' : 'b');

/* The mark of a mine spot over the ground of an owned cell that has no mine: a small diamond,
   drawn in 0..1 cell units from the cell's corner. */
const SPOT_PATH = 'M.5 .26L.74 .5L.5 .74L.26 .5Z';
const CROSS_PATH = 'M.3 .3L.7 .7M.7 .3L.3 .7';

/** A piece, drawn at the full cell: its drawing carries its own margins and shadow. */
function Piece({ href }: { href: string }) {
  return <image href={href} x={0} y={0} width={1} height={1} />;
}

function BuildingMark({ building, theme }: { building: Building; theme: string }) {
  const { owner, kind, x, y } = building;
  const name = `${seatName(owner)} ${kindName(kind)} at ${x},${y}`;
  return (
    <g className={`building ${kind} ${side(owner)}`} transform={`translate(${x} ${y})`}>
      <title>{name}</title>
      <Piece href={pieceUrl(theme, `${kind}-${sideName(owner)}`)} />
    </g>
  );
}

/** A unit; one on a cut-off cell is drawn faded, since it dies at its owner's next turn. */
function UnitMark({ unit, doomed, theme }: { unit: Unit; doomed: boolean; theme: string }) {
  const { owner, level, x, y } = unit;
  return (
    <g
      className={`unit ${side(owner)}${doomed ? ' doomed' : ''}`}
      transform={`translate(${x} ${y})`}
    >
      <title>{`${seatName(owner)} unit level ${level} at ${x},${y}${doomed ? `, ${doomNote(unit)}` : ''}`}</title>
      <Piece href={pieceUrl(theme, `unit-${sideName(owner)}-${level}`)} />
    </g>
  );
}

interface RemovedProps {
  owner: Seat;
  level: Level;
  x: number;
  y: number;
  theme: string;
}

/** A unit the turn removed: its piece, faded, under a cross. */
function RemovedMark({ owner, level, x, y, theme }: RemovedProps) {
  return (
    <g className={`removed ${side(owner)}`} transform={`translate(${x} ${y})`}>
      <title>{`${seatName(owner)} unit level ${level} removed at ${x},${y}`}</title>
      <g className="faded">
        <Piece href={pieceUrl(theme, `unit-${sideName(owner)}-${level}`)} />
      </g>
      <path className="cross casing" d={CROSS_PATH} />
      <path className="cross" d={CROSS_PATH} />
    </g>
  );
}

function SeatSummary({ frame, seat }: { frame: IceAndFireFrame; seat: Seat }) {
  return (
    <div className={`iaf-seat ${side(seat)}`}>
      <span className="name">{seatName(seat)}</span>
      <span title="Gold">{frame.gold[seat]} gold</span>
      <span title="Income per turn">{signed(frame.income[seat])}</span>
      <span title="Military power">power {frame.military[seat]}</span>
    </div>
  );
}

interface Tile {
  x: number;
  y: number;
  href: string;
  flip: boolean;
  /** A mine spot that holds no mine. */
  spot: boolean;
  owned: boolean;
}

const ARROW_KEYS: Record<string, Point> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

/** The picker over the map, placed from the cell's position in the board's units. */
function PickerView({
  picker,
  edit,
  gutter,
  theme,
}: {
  picker: Picker;
  edit: EditProps;
  gutter: number;
  theme: string;
}) {
  const [x, y] = picker.at;
  const left = ((x + 0.5 + gutter) / (SIZE + gutter)) * 100;
  const top = ((y + 0.5 + gutter) / (SIZE + gutter)) * 100;
  const horizontal = x >= SIZE / 2 ? 'to-left' : 'to-right';
  const vertical = y >= SIZE - 4 ? 'to-top' : y < 2 ? 'to-bottom' : 'to-middle';
  return (
    <div
      className={`iaf-picker ${horizontal} ${vertical}`}
      style={{ left: `${left}%`, top: `${top}%` }}
      role="group"
      aria-label={`Actions at ${x}, ${y}`}
      onKeyDown={(event) => onPickerKey(event, edit.onClosePicker)}
    >
      {picker.options.map((option) => (
        <button
          key={option.command}
          type="button"
          className="pick"
          disabled={option.disabled}
          aria-label={optionName(option, x, y)}
          title={option.why === undefined ? option.command : `${option.detail}: ${option.why}`}
          onClick={() => edit.onPick(option)}
        >
          <img src={pieceUrl(theme, pieceName(option.piece, edit.seat))} alt="" />
          <span className="pick-label">
            {option.label}
            {option.key !== null && <kbd>{option.key}</kbd>}
          </span>
          <span className="pick-detail">
            {option.detail}
            {option.why !== undefined && <em>{option.why}</em>}
          </span>
        </button>
      ))}
      <button
        type="button"
        className="pick close"
        aria-label="Close the actions"
        onClick={edit.onClosePicker}
      >
        <CloseIcon />
      </button>
    </div>
  );
}

/** The layer of the editor: marks, then one clickable square per cell. */
function EditLayer({ frame, edit }: { frame: IceAndFireFrame; edit: EditProps }) {
  const taken = changedCells(edit.start, frame);
  const selectedUnit = frame.units.find((u) => u.id === edit.selected) ?? null;
  const hover = edit.hover;
  const aim =
    selectedUnit !== null && hover !== null ? arrow([selectedUnit.x, selectedUnit.y], hover) : null;
  return (
    <>
      <g className="edit-marks">
        {taken.map(([x, y]) => (
          <rect
            key={`k${x},${y}`}
            className="taken"
            x={x + 0.03}
            y={y + 0.03}
            width={0.94}
            height={0.94}
          />
        ))}
        {frame.units
          .filter((u) => edit.movable.has(u.id))
          .map((u) => (
            <circle key={`v${u.id}`} className="movable" cx={u.x + 0.5} cy={u.y + 0.5} r={0.47} />
          ))}
        {selectedUnit !== null && (
          <rect
            className="selected"
            x={selectedUnit.x + 0.04}
            y={selectedUnit.y + 0.04}
            width={0.92}
            height={0.92}
          />
        )}
        {edit.targets?.map(([x, y]) => (
          <circle key={`t${x},${y}`} className="target" cx={x + 0.5} cy={y + 0.5} r={0.16} />
        ))}
        {aim !== null && (
          <g className="aim">
            <line className="casing" x1={aim.x1} y1={aim.y1} x2={aim.x2} y2={aim.y2} />
            <polygon className="casing" points={aim.head} />
            <line className="shaft" x1={aim.x1} y1={aim.y1} x2={aim.x2} y2={aim.y2} />
            <polygon className="tip" points={aim.head} />
          </g>
        )}
        {edit.picker !== null && (
          <rect
            className="selected picked"
            x={edit.picker.at[0] + 0.04}
            y={edit.picker.at[1] + 0.04}
            width={0.92}
            height={0.92}
          />
        )}
        {edit.marked != null && (
          <rect
            className="selected marked"
            x={edit.marked[0] + 0.04}
            y={edit.marked[1] + 0.04}
            width={0.92}
            height={0.92}
          />
        )}
        <rect
          className="cursor"
          x={edit.cursor[0] + 0.02}
          y={edit.cursor[1] + 0.02}
          width={0.96}
          height={0.96}
        />
      </g>
      <g className="hits">
        {INDEXES.flatMap((y) =>
          INDEXES.map((x) => {
            const reason = edit.reasons.get(`${x},${y}`);
            return (
              <rect
                key={`${x},${y}`}
                className="hit"
                x={x}
                y={y}
                width={1}
                height={1}
                data-cell={`${x},${y}`}
                onClick={() => edit.onCell([x, y])}
                onMouseEnter={() => edit.onHover([x, y])}
              >
                {reason !== undefined && <title>{`Refused: ${reason}`}</title>}
              </rect>
            );
          }),
        )}
      </g>
    </>
  );
}

/** The marks over the pieces: a dashed square, a circle or an arrow. */
function ActionMarks({ marks, earlier }: { marks: Marks; earlier: boolean }) {
  if (marks.built.length + marks.trained.length + marks.moved.length === 0) return null;
  return (
    <g className={earlier ? 'last earlier' : 'last'}>
      {marks.built.map(({ x, y, kind }) => (
        <rect
          key={`b${x},${y}`}
          className="built"
          x={x + 0.06}
          y={y + 0.06}
          width={0.88}
          height={0.88}
        >
          <title>{`Built ${kind} at ${x},${y}`}</title>
        </rect>
      ))}
      {marks.trained.map(({ id, x, y, level }) => (
        <circle key={`t${id}`} className="trained" cx={x + 0.5} cy={y + 0.5} r={0.43}>
          <title>{`Trained level ${level} unit at ${x},${y}`}</title>
        </circle>
      ))}
      {marks.moved.map(({ id, from, to }) => (
        <MoveArrow key={`m${id}`} from={from} to={to} />
      ))}
    </g>
  );
}

/** The crosses of the units removed. */
function RemovedUnits({
  marks,
  earlier,
  theme,
}: {
  marks: Marks;
  earlier: boolean;
  theme: string;
}) {
  if (marks.removed.length === 0) return null;
  return (
    <g className={earlier ? 'removed-units earlier' : 'removed-units'}>
      {marks.removed.map(({ id, owner, level, x, y }) => (
        <RemovedMark key={id} owner={owner} level={level} x={x} y={y} theme={theme} />
      ))}
    </g>
  );
}

/**
 * The board. It changes all at once: until the drawings of the chosen themes are loaded, it keeps
 * the position and the themes it shows, so that no cell changes before the unit that takes it.
 */
export default function Board({ frame, ...rest }: BoardProps) {
  const theme = useShownTheme();
  const { pieces, board } = theme;
  const [drawn, setDrawn] = useState({ frame, pieces, board });
  if (
    theme.state !== 'loading' &&
    (drawn.frame !== frame || drawn.pieces !== pieces || drawn.board !== board)
  ) {
    setDrawn({ frame, pieces, board });
  }
  return (
    <>
      <BoardView {...rest} {...drawn} />
      {theme.state === 'broken' && (
        <p className="iaf-theme-lost" role="status">
          {theme.old
            ? 'This theme could not be loaded. The old one stays until it loads.'
            : 'Some drawings could not be loaded. They are asked for again.'}
        </p>
      )}
    </>
  );
}

function BoardView({
  frame,
  pieces,
  board,
  showCoordinates,
  edit,
}: BoardProps & { pieces: string; board: string }) {
  const ground = boardThemeOf(board);
  const built = new Set(frame.buildings.map((b) => `${b.x},${b.y}`));
  const spotCells = new Set(frame.mine_spots.map(([x, y]) => `${x},${y}`));
  const tiles: Tile[] = [];
  for (let y = 0; y < SIZE; y++) {
    for (let x = 0; x < SIZE; x++) {
      const owner = frame.owner[y]?.[x] ?? null;
      const mineSpot = spotCells.has(`${x},${y}`);
      const name = groundName({
        void: frame.void[y]?.[x] === true,
        owner,
        active: frame.active[y]?.[x] === true,
        mineSpot,
      });
      tiles.push({
        x,
        y,
        href: groundUrl(ground.id, name),
        flip: ground.mirror && mirrored(x, y),
        spot: mineSpot && !built.has(`${x},${y}`),
        owned: owner !== null,
      });
    }
  }
  const marks = splitMarks(frame);
  const answer = answerText(frame);
  const toMove = toMoveText(frame);
  const label = boardLabel(frame);
  const gutter = gutterOf(showCoordinates);

  return (
    <div
      className={`iaf${showCoordinates ? '' : ' coords-off'}`}
      role="group"
      aria-label={label}
      data-pieces={pieces}
      data-board={ground.id}
    >
      <div className="iaf-strip">
        <div className="iaf-turn">
          <span>{turnText(frame)}</span>
          {toMove !== '' && (
            <span className={`to-move${frame.to_move === null ? '' : ` ${side(frame.to_move)}`}`}>
              {toMove}
            </span>
          )}
        </div>
        <div className="iaf-seats">
          {SEATS.map((seat) => (
            <SeatSummary key={seat} frame={frame} seat={seat} />
          ))}
        </div>
        <div className="iaf-answer" title={answer === '' ? undefined : answer}>
          {answer}
        </div>
      </div>
      <div
        className={`iaf-map${edit === undefined ? '' : ' editing'}`}
        {...(edit === undefined
          ? {}
          : {
              tabIndex: 0,
              role: 'application',
              'aria-label':
                'Turn editor map. Arrow keys move the cell cursor, Enter acts on it as a click would, Escape unselects.',
              'aria-describedby': 'iaf-cell-note',
              onMouseLeave: () => edit.onHover(null),
              onKeyDown: (event: KeyboardEvent) => onMapKey(event, edit),
            })}
      >
        {edit !== undefined && (
          <div id="iaf-cell-note" className="visually-hidden" aria-live="polite">
            {describeCell(frame, edit.cursor, edit.seat, edit.movable, edit.reasons, edit.targets)}
          </div>
        )}
        <svg
          className="iaf-svg"
          viewBox={`${-gutter} ${-gutter} ${SIZE + gutter} ${SIZE + gutter}`}
          preserveAspectRatio="xMidYMid meet"
          aria-hidden="true"
        >
          <g className="coords">
            {INDEXES.map((i) => (
              <text key={`x${i}`} className="coord" x={i + 0.5} y={-0.4}>
                {i}
              </text>
            ))}
            {INDEXES.map((i) => (
              <text key={`y${i}`} className="coord" x={-0.45} y={i + 0.5}>
                {i}
              </text>
            ))}
          </g>
          <g className="tiles">
            {tiles.map(({ x, y, href, flip, spot, owned }) => (
              <image
                key={`${x},${y}`}
                className="tile"
                href={href}
                x={x}
                y={y}
                width={1}
                height={1}
                preserveAspectRatio="none"
                transform={flip ? `matrix(-1 0 0 1 ${2 * x + 1} 0)` : undefined}
              >
                {spot && !owned && <title>{`Mine spot at ${x},${y}`}</title>}
              </image>
            ))}
          </g>
          <g className="spots">
            {tiles
              .filter(({ spot, owned }) => spot && owned)
              .map(({ x, y }) => (
                <path
                  key={`${x},${y}`}
                  className="spot"
                  d={SPOT_PATH}
                  transform={`translate(${x} ${y})`}
                >
                  <title>{`Mine spot at ${x},${y}`}</title>
                </path>
              ))}
          </g>
          <g className="buildings">
            {frame.buildings.map((building) => (
              <BuildingMark
                key={`${building.x},${building.y}`}
                building={building}
                theme={pieces}
              />
            ))}
          </g>
          <RemovedUnits marks={marks.earlier} earlier theme={pieces} />
          <RemovedUnits marks={marks.now} earlier={false} theme={pieces} />
          <g className="units">
            {frame.units.map((unit) => (
              <UnitMark key={unit.id} unit={unit} doomed={isDoomed(frame, unit)} theme={pieces} />
            ))}
          </g>
          <g className="hatches">
            {SEATS.flatMap((seat) =>
              inactiveCells(frame, seat).map(([x, y]) => (
                <path key={`${x},${y}`} className={`hatch ${side(seat)}`} d={hatchPath([[x, y]])} />
              )),
            )}
          </g>
          <ActionMarks marks={marks.earlier} earlier />
          <ActionMarks marks={marks.now} earlier={false} />
          {edit !== undefined && <EditLayer frame={frame} edit={edit} />}
        </svg>
        {edit?.picker != null && (
          <PickerView picker={edit.picker} edit={edit} gutter={gutter} theme={pieces} />
        )}
      </div>
    </div>
  );
}

/** Arrow keys move the cursor, Enter and Space act on its cell; the page does not see them. */
function onMapKey(event: KeyboardEvent, edit: EditProps) {
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  const step = ARROW_KEYS[event.key];
  if (step !== undefined && edit.picker !== null) {
    // The arrows are the open picker's.
    event.preventDefault();
    event.stopPropagation();
    focusOption();
  } else if (step !== undefined) {
    event.preventDefault();
    event.stopPropagation();
    const x = Math.min(SIZE - 1, Math.max(0, edit.cursor[0] + step[0]));
    const y = Math.min(SIZE - 1, Math.max(0, edit.cursor[1] + step[1]));
    edit.onCursor([x, y]);
  } else if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault();
    event.stopPropagation();
    if (edit.picker === null) edit.onCell(edit.cursor, true);
  }
}

function MoveArrow({ from, to }: { from: Point; to: Point }) {
  const a = arrow(from, to);
  if (a === null) return null;
  return (
    <g className="move">
      <title>{`Moved from ${from[0]},${from[1]} to ${to[0]},${to[1]}`}</title>
      <line className="casing" x1={a.x1} y1={a.y1} x2={a.x2} y2={a.y2} />
      <polygon className="casing" points={a.head} />
      <line className="shaft" x1={a.x1} y1={a.y1} x2={a.x2} y2={a.y2} />
      <polygon className="tip" points={a.head} />
    </g>
  );
}
