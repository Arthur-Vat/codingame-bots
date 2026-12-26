import './board.css';
import {
  memo,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
  type ReactNode,
} from 'react';
import { CloseIcon } from '../../Icons';
import { CellNote } from './CellNote';
import { EditMarks, Hits, Lifted, Spotlight, type EditProps } from './EditLayer';
import { BuildingMark, Piece, RemovedUnits, UnitMark, buildingUrl, side, unitUrl } from './Pieces';
import { MoveMarks } from './MoveMarks';
import { focusOption, onPickerKey, optionName } from './focus';
import { changeBetween, type Change } from './glide';
import { useShownTheme } from './shownTheme';
import { splitMarks } from './steps';
import { boardThemeOf, groundName, groundUrl, mirrored, pieceName, pieceUrl } from './themes';
import {
  SIZE,
  answerText,
  arrow,
  boardLabel,
  hatchPath,
  inactiveCells,
  isDoomed,
  seatName,
  signed,
  toMoveText,
  turnText,
  type IceAndFireFrame,
  type Marks,
  type Point,
  type Seat,
} from './view';
import { describeCell, type Picker } from './turn';
import { useDrag } from './useDrag';

export type { EditProps } from './EditLayer';
export type { IceAndFireFrame } from './view';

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
  /** What stands against the right edge of the cells: the evaluation bar. */
  edge?: ReactNode;
}

const INDEXES = Array.from({ length: SIZE }, (_, i) => i);
/** The room the coordinates take, left of and above the cells, in cell units; none when they are hidden, so that the cells take the whole map (a phone's width). */
const GUTTER = 0.9;
const gutterOf = (showCoordinates: boolean) => (showCoordinates ? GUTTER : 0);
const SEATS: Seat[] = [0, 1];

/* The mark of a mine spot over the ground of an owned cell that has no mine: a small diamond,
   drawn in 0..1 cell units from the cell's corner. */
const SPOT_PATH = 'M.5 .26L.74 .5L.5 .74L.26 .5Z';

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
      {localStorage.getItem('studio.moves') === 'arrow' &&
        marks.moved.map(({ id, from, to }) => <MoveArrow key={`m${id}`} from={from} to={to} />)}
    </g>
  );
}

/**
 * The board. It changes all at once: until the drawings of the chosen themes are loaded, it keeps
 * the position and the themes it shows, so that no cell changes before the unit that takes it. The
 * position it leaves is kept, for what glides and fades from it (glide.ts).
 */
export default function Board({ frame, ...rest }: BoardProps) {
  const theme = useShownTheme();
  const { pieces, board } = theme;
  const [drawn, setDrawn] = useState({ frame, pieces, board, before: frame, step: 0 });
  if (theme.state !== 'loading') {
    if (drawn.frame !== frame) {
      setDrawn({ frame, pieces, board, before: drawn.frame, step: drawn.step + 1 });
    } else if (drawn.pieces !== pieces || drawn.board !== board) {
      setDrawn({ ...drawn, pieces, board, before: frame });
    }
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

/** The ground of the cells, all or those given. */
function tilesOf(frame: IceAndFireFrame, board: string, only?: readonly Point[]): Tile[] {
  const ground = boardThemeOf(board);
  const built = new Set(frame.buildings.map((b) => `${b.x},${b.y}`));
  const spotCells = new Set(frame.mine_spots.map(([x, y]) => `${x},${y}`));
  const cells = only ?? INDEXES.flatMap((y) => INDEXES.map((x): Point => [x, y]));
  return cells.map(([x, y]) => {
    const owner = frame.owner[y]?.[x] ?? null;
    const mineSpot = spotCells.has(`${x},${y}`);
    const name = groundName({
      void: frame.void[y]?.[x] === true,
      owner,
      active: frame.active[y]?.[x] === true,
      mineSpot,
    });
    return {
      x,
      y,
      href: groundUrl(ground.id, name),
      flip: ground.mirror && mirrored(x, y),
      spot: mineSpot && !built.has(`${x},${y}`),
      owned: owner !== null,
    };
  });
}

function TileImage({ tile, name }: { tile: Tile; name: string }) {
  const { x, y, href, flip, spot, owned } = tile;
  return (
    <image
      className={name}
      href={href}
      x={x}
      y={y}
      width={1}
      height={1}
      preserveAspectRatio="none"
      transform={flip ? `matrix(-1 0 0 1 ${2 * x + 1} 0)` : undefined}
    >
      {name === 'tile' && spot && !owned && <title>{`Mine spot at ${x},${y}`}</title>}
    </image>
  );
}

/**
 * The ground, drawn again only when the position changes, not with the pointer. The old ground of
 * the cells that change fades over the new one, as the units glide.
 */
const Ground = memo(function Ground({
  frame,
  before,
  board,
  step,
  change,
}: {
  frame: IceAndFireFrame;
  before: IceAndFireFrame;
  board: string;
  step: number;
  change: Change;
}) {
  const tiles = tilesOf(frame, board);
  return (
    <>
      <g className="tiles">
        {tiles.map((tile) => (
          <TileImage key={`${tile.x},${tile.y}`} tile={tile} name="tile" />
        ))}
      </g>
      {change.ground.length > 0 && (
        <g key={step} className="was-tiles">
          {tilesOf(before, board, change.ground).map((tile) => (
            <TileImage key={`${tile.x},${tile.y}`} tile={tile} name="was" />
          ))}
        </g>
      )}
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
    </>
  );
});

interface Drawn {
  frame: IceAndFireFrame;
  pieces: string;
  board: string;
  /** The position drawn before this one, or this one when nothing is to move. */
  before: IceAndFireFrame;
  /** Counts the positions drawn, so that what fades starts anew with each. */
  step: number;
}

function BoardView({
  frame,
  pieces,
  board,
  before,
  step,
  showCoordinates,
  edit,
  edge,
}: BoardProps & Drawn) {
  const ground = boardThemeOf(board);
  const change = useMemo(() => changeBetween(before, frame), [before, frame]);
  const marks = splitMarks(frame);
  const answer = answerText(frame);
  const toMove = toMoveText(frame);
  const label = boardLabel(frame);
  const gutter = gutterOf(showCoordinates);
  const { svg, drag, dropped, handlers } = useDrag(frame, edit, gutter);
  const map = useRef<HTMLDivElement>(null);
  const stateOf = (id: number): string => {
    if (drag?.id === id) return 'lifted';
    if (dropped.has(id)) return 'dropped';
    return change.fresh.has(id) ? 'fresh' : '';
  };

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
        ref={map}
        style={{ '--gutter': `${(gutter / (SIZE + gutter)) * 100}%` } as CSSProperties}
        className={`iaf-map${edit === undefined ? '' : ' editing'}${drag === null || drag.home ? '' : ' dragging'}`}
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
          ref={svg}
          className={change.still ? 'iaf-svg still' : 'iaf-svg'}
          {...(edit === undefined ? {} : handlers)}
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
          <Ground frame={frame} before={before} board={board} step={step} change={change} />
          <g className="buildings">
            {frame.buildings.map((building) => (
              <BuildingMark
                key={`${building.x},${building.y}`}
                building={building}
                theme={pieces}
                fresh={change.built.has(`${building.x},${building.y}`)}
              />
            ))}
          </g>
          {edit !== undefined && <Spotlight frame={frame} edit={edit} />}
          {change.gone.length + change.razed.length > 0 && (
            <g key={`gone${step}`} className="leaving" aria-hidden="true">
              {change.razed.map(({ owner, kind, x, y }) => (
                <g key={`${x},${y}`} className="gone" transform={`translate(${x} ${y})`}>
                  <Piece href={buildingUrl(pieces, { owner, kind })} />
                </g>
              ))}
              {change.gone.map(({ id, owner, level, x, y }) => (
                <g key={id} className="gone" transform={`translate(${x} ${y})`}>
                  <Piece href={unitUrl(pieces, { owner, level })} />
                </g>
              ))}
            </g>
          )}
          <RemovedUnits marks={marks.earlier} earlier theme={pieces} />
          <RemovedUnits marks={marks.now} earlier={false} theme={pieces} />
          <MoveMarks marks={marks.earlier} frame={frame} theme={pieces} earlier />
          <MoveMarks marks={marks.now} frame={frame} theme={pieces} earlier={false} />
          <g className="units">
            {frame.units.map((unit) => (
              <UnitMark
                key={unit.id}
                unit={unit}
                at={dropped.get(unit.id)}
                doomed={isDoomed(frame, unit)}
                theme={pieces}
                state={stateOf(unit.id)}
              />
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
          {edit !== undefined && <EditMarks frame={frame} edit={edit} drag={drag} />}
          {drag !== null && <Lifted frame={frame} drag={drag} theme={pieces} />}
          {edit !== undefined && <Hits frame={frame} edit={edit} />}
        </svg>
        {edge}
        <CellNote
          frame={frame}
          map={map}
          gutter={gutter}
          playing={edit !== undefined}
          hidden={drag !== null || edit?.picker != null}
        />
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
