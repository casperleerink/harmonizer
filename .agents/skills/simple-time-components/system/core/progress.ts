import { meter } from "./meter";
import type { Color } from "./tokens";
import { valueControl } from "./value-control";
import type { Words } from "./writing";

/**
 * How far a task has come: a bar that fills from its start, under the name of the task and how far it is. Those are written like the name and the value of a fader.
 * While nobody knows how far the task is, a part of the bar `sweep` of its length runs along it instead, once every `turn` milliseconds.
 * A spinner says only that something is under way, where a bar has no room or no reason: a ring with a quarter of it lit, that turns once every `turn` milliseconds.
 * Small and medium it is as big as the icon of a control of that size, so it can stand where an icon would. Large it stands alone in an empty place.
 * With reduced motion neither of them moves. The bar is full and the ring is whole, and both fade to `faint` and back. Sizes in points.
 */
export const progress = {
  bar: meter.bar,
  gap: valueControl.gap,
  track: meter.track,
  fill: "ink",
  label: valueControl.label,
  value: valueControl.value,
  sweep: 0.4,
  turn: 1600,
  faint: 0.4,
  spinner: { sizes: { sm: 14, md: 16, lg: 24 }, stroke: 2, turn: 800 },
} as const satisfies {
  bar: number;
  gap: number;
  track: Color;
  fill: Color;
  label: Words;
  value: Words;
  sweep: number;
  turn: number;
  faint: number;
  spinner: { sizes: Record<string, number>; stroke: number; turn: number };
};

export type SpinnerSize = keyof typeof progress.spinner.sizes;
