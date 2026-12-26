import { useEffect, useRef, useState, type PointerEvent, type RefObject } from 'react';
import type { EditProps } from './EditLayer';
import { SLOP, cellOf, isSame, pointAt, takesDrop } from './drag';
import { GLIDE_MS } from './glide';
import type { IceAndFireFrame, Point } from './view';

/** A unit under the pointer, or on its way back to its cell. */
export interface Drag {
  id: number;
  /** The press it comes from. */
  press: number;
  /** Where the pointer is, in cells. */
  at: Point;
  over: Point | null;
  /** Held by a finger, which hides what is under it. */
  touch: boolean;
  /** Let go where it cannot stay: it glides back to its cell. */
  home: boolean;
}

/** A press on a unit, which becomes a drag once the pointer has moved. */
interface Press {
  id: number;
  /** Counts the presses. */
  count: number;
  x: number;
  y: number;
  pointer: number;
  moving: boolean;
}

export interface Dragging {
  svg: RefObject<SVGSVGElement | null>;
  drag: Drag | null;
  /** The units dropped, shown at their new cell until the preview has them there. */
  dropped: ReadonlyMap<number, Point>;
  handlers: {
    onPointerDown: (event: PointerEvent) => void;
    onPointerMove: (event: PointerEvent) => void;
    onPointerUp: (event: PointerEvent) => void;
    onPointerCancel: (event: PointerEvent) => void;
    onLostPointerCapture: (event: PointerEvent) => void;
    onClickCapture: (event: { stopPropagation: () => void }) => void;
  };
}

const NOTHING: ReadonlyMap<number, Point> = new Map();

/** Drag and drop of the units that can move, by mouse, pen or finger; a click stays a click. */
export function useDrag(
  frame: IceAndFireFrame,
  edit: EditProps | undefined,
  gutter: number,
): Dragging {
  const svg = useRef<SVGSVGElement>(null);
  const press = useRef<Press | null>(null);
  const presses = useRef(0);
  /** The click that ends a drag is not one on a cell. */
  const swallow = useRef(false);
  const [drag, setDrag] = useState<Drag | null>(null);
  const [dropped, setDropped] = useState(NOTHING);

  // Adjusted while rendering: the turn is over, Escape has unselected the unit, or the preview has
  // answered (the unit is at its new cell, or back at its own).
  if (drag !== null) {
    const there = edit !== undefined && frame.units.some((unit) => unit.id === drag.id);
    if (!there) setDrag(null);
    else if (!drag.home && edit.selected !== drag.id) setDrag({ ...drag, over: null, home: true });
  }
  if (dropped.size > 0 && edit?.pending !== true) setDropped(NOTHING);

  useEffect(() => {
    if (drag?.home !== true) return;
    if (press.current?.count === drag.press) {
      // Escape, with the button still down.
      press.current = null;
      swallow.current = true;
    }
    const timer = setTimeout(() => setDrag((now) => (now?.home === true ? null : now)), GLIDE_MS);
    return () => clearTimeout(timer);
  }, [drag]);

  // `touch-action` keeps a finger on a unit from scrolling the page; Safari also needs this.
  useEffect(() => {
    const map = svg.current;
    const hold = (event: TouchEvent) => {
      if (press.current !== null && event.cancelable) event.preventDefault();
    };
    map?.addEventListener('touchmove', hold, { passive: false });
    return () => map?.removeEventListener('touchmove', hold);
  }, []);

  const under = (event: PointerEvent): Point => {
    const box = svg.current?.getBoundingClientRect();
    return box === undefined ? [-1, -1] : pointAt(event.clientX, event.clientY, box, gutter);
  };
  const letGo = () => {
    const held = press.current;
    press.current = null;
    if (held?.moving === true) {
      setDrag((now) => (now === null ? null : { ...now, over: null, home: true }));
    }
  };

  /** The pointer that holds the unit is lost; another one, a second finger say, does not count. */
  const onLost = (event: PointerEvent) => {
    if (press.current?.pointer === event.pointerId) letGo();
  };

  return {
    svg,
    drag,
    dropped,
    handlers: {
      onPointerDown: (event) => {
        swallow.current = false;
        if (edit === undefined || !event.isPrimary || event.button !== 0) return;
        const cell = cellOf(under(event));
        const unit = frame.units.find((u) => isSame([u.x, u.y], cell));
        if (unit === undefined || !edit.movable.has(unit.id)) return;
        letGo();
        press.current = {
          id: unit.id,
          count: (presses.current += 1),
          x: event.clientX,
          y: event.clientY,
          pointer: event.pointerId,
          moving: false,
        };
      },
      onPointerMove: (event) => {
        const held = press.current;
        if (held === null || held.pointer !== event.pointerId || edit === undefined) return;
        if (event.buttons === 0) {
          // Released outside the map, before it was a drag.
          letGo();
          return;
        }
        const touch = event.pointerType === 'touch';
        if (!held.moving) {
          const far = Math.hypot(event.clientX - held.x, event.clientY - held.y);
          if (far < (touch ? SLOP.touch : SLOP.mouse)) return;
          held.moving = true;
          // A finger's events (some pens' too) already go to the cell pressed; taken from there, the
          // browser would see the drag as a scroll and cancel it.
          if (!(event.target as Element).hasPointerCapture(event.pointerId)) {
            svg.current?.setPointerCapture(event.pointerId);
          }
          edit.onGrab(held.id);
        }
        const at = under(event);
        setDrag({ id: held.id, press: held.count, at, over: cellOf(at), touch, home: false });
      },
      onPointerUp: (event) => {
        const held = press.current;
        if (held?.pointer !== event.pointerId) return;
        if (!held.moving) {
          press.current = null;
          return;
        }
        swallow.current = true;
        const cell = cellOf(under(event));
        const unit = frame.units.find((u) => u.id === held.id);
        if (edit === undefined || unit === undefined || cell === null) return letGo();
        if (!takesDrop(cell, [unit.x, unit.y], edit.targets, frame.void)) {
          if (!isSame(cell, [unit.x, unit.y])) edit.onMiss(cell);
          return letGo();
        }
        press.current = null;
        setDrag(null);
        setDropped(new Map(dropped).set(held.id, cell));
        edit.onDrop(held.id, cell);
      },
      onPointerCancel: onLost,
      onLostPointerCapture: onLost,
      onClickCapture: (event) => {
        if (!swallow.current) return;
        swallow.current = false;
        event.stopPropagation();
      },
    },
  };
}
