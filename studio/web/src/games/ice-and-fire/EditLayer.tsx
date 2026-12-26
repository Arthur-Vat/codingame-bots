import { isSame } from './drag';
import type { Drag } from './useDrag';
import { Piece, unitUrl } from './Pieces';
import { changedCells, type Picker, type PickerOption } from './turn';
import { SIZE, type IceAndFireFrame, type Point, type Seat } from './view';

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
  /** The cells the selected unit can move to; absent while they are not known. */
  targets?: readonly Point[] | undefined;
  /** The list is being checked: the board does not show its last command yet. */
  pending?: boolean;
  picker: Picker | null;
  /** The cell of the action pointed at in the turn's list. */
  marked?: Point | null;
  /** The reasons of rejected commands by cell key `x,y`. */
  reasons: ReadonlyMap<string, string>;
  onCell: (cell: Point, keyboard?: boolean) => void;
  onHover: (cell: Point | null) => void;
  onCursor: (cell: Point) => void;
  /** A unit is dragged: it is the one selected. */
  onGrab: (id: number) => void;
  /** The unit dragged is let go on a cell it can move to. */
  onDrop: (id: number, cell: Point) => void;
  /** The unit dragged is let go on a cell it cannot move to. */
  onMiss: (cell: Point) => void;
  onPick: (option: PickerOption) => void;
  onClosePicker: () => void;
}

const INDEXES = Array.from({ length: SIZE }, (_, i) => i);

const selectedUnit = (frame: IceAndFireFrame, edit: EditProps) =>
  frame.units.find((unit) => unit.id === edit.selected) ?? null;

/** The land the selected unit cannot reach, in a light shade: its cells stay bright. */
export function Spotlight({ frame, edit }: { frame: IceAndFireFrame; edit: EditProps }) {
  const unit = selectedUnit(frame, edit);
  const targets = edit.targets ?? [];
  if (unit === null || targets.length === 0) return null;
  const bright = new Set([[unit.x, unit.y] as const, ...targets].map(([x, y]) => `${x},${y}`));
  const shade = INDEXES.flatMap((y) =>
    INDEXES.filter((x) => frame.void[y]?.[x] === false && !bright.has(`${x},${y}`)).map(
      (x) => `M${x} ${y}h1v1h-1z`,
    ),
  );
  return <path className="shade" d={shade.join('')} />;
}

/** A square just inside a cell. */
function Square({ at: [x, y], inset, name }: { at: Point; inset: number; name: string }) {
  const size = 1 - 2 * inset;
  return <rect className={name} x={x + inset} y={y + inset} width={size} height={size} />;
}

/** A cell the selected unit can move to: framed in white, or in orange where it takes a piece. */
function Target({ at, takes, on }: { at: Point; takes: boolean; on: boolean }) {
  const [x, y] = at;
  const frame = { x: x + 0.09, y: y + 0.09, width: 0.82, height: 0.82, rx: 0.17 };
  return (
    <g className={`target${takes ? ' takes' : ''}${on ? ' on' : ''}`}>
      <rect className="casing" {...frame} />
      <rect className="line" {...frame} />
    </g>
  );
}

/** The marks over the pieces. */
export function EditMarks({
  frame,
  edit,
  drag,
}: {
  frame: IceAndFireFrame;
  edit: EditProps;
  drag: Drag | null;
}) {
  const unit = selectedUnit(frame, edit);
  const targets = unit === null ? [] : (edit.targets ?? []);
  const over = drag === null ? edit.hover : drag.over;
  const pieces = [...frame.units, ...frame.buildings].filter((piece) => piece.owner !== edit.seat);
  return (
    <g className="edit-marks">
      {changedCells(edit.start, frame).map((at) => (
        <Square key={`k${at.join()}`} at={at} inset={0.03} name="taken" />
      ))}
      {/* Once a unit shows where it can go, the rings of the others would only distract. */}
      {targets.length === 0 &&
        frame.units
          .filter((u) => edit.movable.has(u.id))
          .map((u) => (
            <circle key={`v${u.id}`} className="movable" cx={u.x + 0.5} cy={u.y + 0.5} r={0.47} />
          ))}
      {unit !== null && <Square at={[unit.x, unit.y]} inset={0.04} name="selected" />}
      {targets.map((at) => (
        <Target
          key={`t${at.join()}`}
          at={at}
          takes={pieces.some((piece) => isSame([piece.x, piece.y], at))}
          on={isSame(over, at)}
        />
      ))}
      {edit.picker !== null && <Square at={edit.picker.at} inset={0.04} name="selected picked" />}
      {edit.marked != null && <Square at={edit.marked} inset={0.04} name="selected marked" />}
      <Square at={edit.cursor} inset={0.02} name="cursor" />
    </g>
  );
}

/** The unit dragged, lifted over the map: under a finger it is larger, and a little above it. */
export function Lifted({
  frame,
  drag,
  theme,
}: {
  frame: IceAndFireFrame;
  drag: Drag;
  theme: string;
}) {
  const unit = frame.units.find((u) => u.id === drag.id);
  if (unit === undefined) return null;
  const [x, y] = drag.home
    ? [unit.x, unit.y]
    : [drag.at[0] - 0.5, drag.at[1] - (drag.touch ? 1.05 : 0.62)];
  return (
    <g
      className={`lifted-unit${drag.home ? ' home' : ''}${drag.touch ? ' touch' : ''}`}
      style={{ transform: `translate(${x}px, ${y}px)` }}
    >
      <g className="lift">
        <Piece href={unitUrl(theme, unit)} />
      </g>
    </g>
  );
}

/** One square per cell, over everything: the pointer's. */
export function Hits({ frame, edit }: { frame: IceAndFireFrame; edit: EditProps }) {
  const grab = new Set(
    frame.units.filter((unit) => edit.movable.has(unit.id)).map(({ x, y }) => `${x},${y}`),
  );
  return (
    <g className="hits">
      {INDEXES.flatMap((y) =>
        INDEXES.map((x) => {
          const at = `${x},${y}`;
          const reason = edit.reasons.get(at);
          return (
            <rect
              key={at}
              className="hit"
              x={x}
              y={y}
              width={1}
              height={1}
              data-cell={at}
              data-grab={grab.has(at) ? '' : undefined}
              onClick={() => edit.onCell([x, y])}
              onMouseEnter={() => edit.onHover([x, y])}
            >
              {reason !== undefined && <title>{`Refused: ${reason}`}</title>}
            </rect>
          );
        }),
      )}
    </g>
  );
}
