import type { Color } from "./tokens";
import type { Range, Unit } from "./value";

/**
 * One bar for each channel of what is measured. A bar grows from `origin`, and takes the colour of the highest zone it reaches into.
 * `level` is how loud a sound is: the one place the system uses colour for anything but danger.
 * `reduction` is how much a compressor takes away, so it grows down from 0. `share` is a part of a whole, like load.
 * `peak` is the line that holds the farthest moment.
 */
export const meter = {
  bar: 4,
  gap: 2,
  peak: 2,
  track: "border",
  kinds: {
    level: {
      unit: "decibel",
      range: { min: -60, max: 6, step: 0.1 },
      origin: -60,
      zones: [
        { from: -60, color: "sound" },
        { from: -12, color: "hot" },
        { from: 0, color: "danger" },
      ],
    },
    reduction: { unit: "decibel", range: { min: -24, max: 0, step: 0.1 }, origin: 0, zones: [{ from: -24, color: "ink" }] },
    share: { unit: "percent", range: { min: 0, max: 100, step: 1 }, origin: 0, zones: [{ from: 0, color: "ink" }] },
  },
} as const satisfies {
  bar: number;
  gap: number;
  peak: number;
  track: Color;
  kinds: Record<string, { unit: Unit; range: Range; origin: number; zones: readonly { from: number; color: Color }[] }>;
};

export type MeterKind = keyof typeof meter.kinds;
