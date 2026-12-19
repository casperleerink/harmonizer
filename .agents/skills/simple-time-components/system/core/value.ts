export type Range = { min: number; max: number; step: number };

const clamp = (value: number, min = 0, max = 1) => Math.min(Math.max(value, min), max);

/** How a value is spread from the lowest to the highest position of a control. */
const scales = {
  linear: {
    position: (value: number, { min, max }: Range) => (value - min) / (max - min),
    value: (position: number, { min, max }: Range) => min + position * (max - min),
  },
  log: {
    position: (value: number, { min, max }: Range) => Math.log(value / min) / Math.log(max / min),
    value: (position: number, { min, max }: Range) => min * (max / min) ** position,
  },
};

const fixed = (value: number, digits: number) => {
  const text = value.toFixed(digits);
  return Number(text) === 0 ? (0).toFixed(digits) : text.replace("-", "−");
};

const whole = (value: number, digits: number) => fixed(value, Number.isInteger(value) ? 0 : digits);

/** What a value measures: how it reads, and how it is spread over a control. */
export const units = {
  plain: { scale: "linear", read: (value: number) => whole(value, 2) },
  percent: { scale: "linear", read: (value: number) => `${fixed(value, 0)}%` },
  decibel: { scale: "linear", read: (value: number) => `${value >= 0.05 ? "+" : ""}${fixed(value, 1)} dB` },
  hertz: { scale: "log", read: (value: number) => (Math.round(value) < 1000 ? `${fixed(value, 0)} Hz` : `${fixed(value / 1000, 1)} kHz`) },
  time: { scale: "log", read: (value: number) => (value < 9.95 ? `${fixed(value, 1)} ms` : Math.round(value) < 1000 ? `${fixed(value, 0)} ms` : `${fixed(value / 1000, 1)} s`) },
  ratio: { scale: "log", read: (value: number) => `${whole(value, 1)}:1` },
  tempo: { scale: "linear", read: (value: number) => `${whole(value, 1)} BPM` },
  pan: { scale: "linear", read: (value: number) => (Math.round(value) === 0 ? "C" : `${value < 0 ? "L" : "R"} ${fixed(Math.abs(value), 0)}`) },
} as const satisfies Record<string, { scale: keyof typeof scales; read: (value: number) => string }>;

export type Unit = keyof typeof units;

export const read = (unit: Unit, value: number) => units[unit].read(value);

/** Where a value sits on its control, from 0 to 1. */
export const positionOf = (unit: Unit, value: number, range: Range) => clamp(scales[units[unit].scale].position(clamp(value, range.min, range.max), range));

/** The value at a position, on the nearest step. */
export const valueAt = (unit: Unit, position: number, range: Range) => {
  const steps = Math.round((scales[units[unit].scale].value(clamp(position), range) - range.min) / range.step);
  return clamp(Number((range.min + steps * range.step).toFixed(10)), range.min, range.max);
};

/**
 * How far a control moves, as a share of its whole range: for an arrow key and for Page Up and Page Down.
 * Shift makes any move `coarse`, Alt makes it `fine`.
 */
export const move = { key: 0.01, page: 0.1, coarse: 10, fine: 0.1 } as const;

export type Modifier = { shiftKey: boolean; altKey: boolean };

/** A position after a move of `share` of the range, like a drag over that share of the control's travel. It can lie past either end. */
export const moved = (position: number, share: number, { shiftKey, altKey }: Modifier) => position + share * (altKey ? move.fine : shiftKey ? move.coarse : 1);

/** A value after a key moved it by `share` of the range. It always moves at least one step. */
export const nudged = (unit: Unit, value: number, range: Range, share: number, modifier: Modifier) => {
  const target = valueAt(unit, moved(positionOf(unit, value, range), share, modifier), range);
  return Math.abs(target - value) < range.step ? clamp(value + Math.sign(share) * range.step, range.min, range.max) : target;
};
