import type { ValueSize } from "./value-control";

/**
 * A dial that is dragged up and down.
 * It is drawn on a square `grid`: a track that opens at the bottom, an arc on it from the origin to the value, and a pointer on the `grip`.
 * `travel` is how far a drag goes from the lowest value to the highest, the same for every knob.
 */
export const knob = {
  grid: 48,
  sweep: 270,
  grip: 14,
  arc: { radius: 20, stroke: 2.5 },
  pointer: { from: 6, to: 10, stroke: 2 },
  travel: 200,
  sizes: { md: 40, lg: 56 },
} as const satisfies {
  grid: number;
  sweep: number;
  grip: number;
  arc: { radius: number; stroke: number };
  pointer: { from: number; to: number; stroke: number };
  travel: number;
  sizes: Record<ValueSize, number>;
};
