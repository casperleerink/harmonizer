import { createNumberInputController, NumberInput, NumberInputControl } from "@ui-sdk/react/number-input";
import { type ComponentProps, type CSSProperties, type KeyboardEvent, type PointerEvent, type ReactNode, useRef, useState } from "react";
import { move, moved, nudged, type Orientation, positionOf, read, type Unit, type ValueSize, valueAt } from "../core";

export type ValueProps = Pick<ComponentProps<typeof NumberInput>, "disabled" | "readOnly" | "name" | "form"> & {
  label: string;
  min: number;
  max: number;
  step?: number;
  /** The value it starts at, and returns to on a double click. */
  defaultValue: number;
  value?: number;
  /** What the value measures: how it reads, and how it is spread over the control. Typing takes the plain number. */
  unit?: Unit;
  /** Where the line to the value starts. The lowest value, unless the control goes both ways from a centre. */
  origin?: number;
  onValueChange?: (value: number) => void;
  onValueCommit?: (value: number) => void;
  size?: ValueSize;
};

type Drawn = {
  control: "knob" | "fader";
  orientation: Orientation;
  /** Whether the grip stays under the pointer: a drag that went past an end then has to come back before the value moves again. */
  pinned: boolean;
  /** How far a drag on this handle goes from the lowest value to the highest. */
  travel: (handle: HTMLElement) => number;
  /** The handle, for a value and an origin that are both a position from 0 to 1. */
  draw: (position: number, origin: number) => ReactNode;
};

const keys: Record<string, number> = {
  ArrowUp: move.key,
  ArrowRight: move.key,
  ArrowDown: -move.key,
  ArrowLeft: -move.key,
  PageUp: move.page,
  PageDown: -move.page,
  Home: -1,
  End: 1,
};

/** A value that is dragged, stepped with keys or typed. A press never moves it, Escape undoes a drag and a double click resets it. */
export const ValueControl = ({
  control,
  orientation,
  pinned,
  travel,
  draw,
  label,
  min,
  max,
  step = 1,
  defaultValue,
  unit = "plain",
  origin = min,
  onValueChange,
  onValueCommit,
  size = "md",
  ...rest
}: ValueProps & Drawn) => {
  const [controller] = useState(createNumberInputController);
  const [dragging, setDragging] = useState(false);
  const drag = useRef<{ pointer: number; position: number; at: number; travel: number; from: number; to: number } | null>(null);
  const last = useRef(rest.value ?? defaultValue);
  const input = useRef<HTMLInputElement>(null);
  const handle = useRef<HTMLSpanElement>(null);
  const range = { min, max, step };
  const still = rest.disabled || rest.readOnly;
  const along = (event: PointerEvent) => (orientation === "vertical" ? -event.clientY : event.clientX);

  const set = (value: number, commit: boolean) => {
    if (controller.setValue(value) && commit) onValueCommit?.(value);
  };

  const stop = (event: { currentTarget: HTMLElement; pointerId?: number }, cancelled = false) => {
    if (!drag.current || (event.pointerId !== undefined && event.pointerId !== drag.current.pointer)) return;
    const { from, to } = drag.current;
    if (cancelled) set(from, false);
    else if (to !== from) onValueCommit?.(to);
    if (event.pointerId !== undefined) event.currentTarget.releasePointerCapture(event.pointerId);
    drag.current = null;
    setDragging(false);
  };

  const press = (event: PointerEvent<HTMLElement>) => {
    if (still || drag.current || event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    drag.current = { pointer: event.pointerId, position: positionOf(unit, last.current, range), at: along(event), travel: travel(event.currentTarget), from: last.current, to: last.current };
    setDragging(true);
  };

  const pull = (event: PointerEvent<HTMLElement>) => {
    if (drag.current?.pointer !== event.pointerId) return;
    const next = moved(drag.current.position, (along(event) - drag.current.at) / drag.current.travel, event);
    drag.current.position = pinned ? next : Math.min(Math.max(next, 0), 1);
    drag.current.at = along(event);
    drag.current.to = valueAt(unit, drag.current.position, range);
    set(drag.current.to, false);
  };

  const key = (event: KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") return stop(event, true);
    if (event.key === "Enter") {
      input.current?.focus();
      return input.current?.select();
    }
    const share = keys[event.key];
    if (still || share === undefined) return;
    event.preventDefault();
    set(nudged(unit, last.current, range, share, event), true);
  };

  return (
    <NumberInput
      data-control={control}
      data-size={size}
      data-orientation={orientation}
      controller={controller}
      min={min}
      max={max}
      step={step}
      defaultValue={defaultValue}
      onValueChange={(value) => value !== null && onValueChange?.(value)}
      onValueCommit={(value) => (value === null ? controller.setValue(last.current) : onValueCommit?.(value))}
      {...rest}
    >
      {(state) => {
        last.current = state.value ?? last.current;
        const [position, start] = [positionOf(unit, last.current, range), positionOf(unit, origin, range)];
        return (
          <>
            <span
              ref={handle}
              data-part="handle"
              data-dragging={dragging ? "" : undefined}
              style={{ "--position": position, "--origin": start } as CSSProperties}
              role="slider"
              tabIndex={rest.disabled ? -1 : 0}
              aria-label={label}
              aria-orientation={orientation}
              aria-valuemin={min}
              aria-valuemax={max}
              aria-valuenow={last.current}
              aria-valuetext={read(unit, last.current)}
              aria-disabled={rest.disabled}
              aria-readonly={rest.readOnly}
              onPointerDown={press}
              onPointerMove={pull}
              onPointerUp={(event) => stop(event)}
              onPointerCancel={(event) => stop(event)}
              onDoubleClick={() => still || set(defaultValue, true)}
              onKeyDown={key}
            >
              {draw(position, start)}
            </span>
            <span data-part="caption">{label}</span>
            <span data-part="value">
              <span data-part="readout" aria-hidden="true">
                {read(unit, last.current)}
              </span>
              <NumberInputControl ref={input} tabIndex={-1} aria-label={label} onKeyDown={(event) => (event.key === "Enter" || event.key === "Escape") && handle.current?.focus()} />
            </span>
          </>
        );
      }}
    </NumberInput>
  );
};
