import type { Look } from "./control";
import type { Color, Radius, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * What a knob and a fader share: a handle that is dragged, with a grip on it, and the name and the value of the control.
 * `look` paints the grip, and its text colour draws the line from `origin` to the value. `width` keeps a row of controls in line.
 */
export const valueControl = {
  gap: 4,
  sizes: { md: { width: 64 }, lg: { width: 80 } },
  look: { fill: "raised", text: "ink" },
  track: "border",
  label: writing.caption,
  value: { ...writing.value, radius: "sm" },
} as const satisfies {
  gap: Space;
  sizes: Record<string, { width: number }>;
  look: Look;
  track: Color;
  label: Words;
  value: Words & { radius: Radius };
};

export type ValueSize = keyof typeof valueControl.sizes;

/** How long a fader's rail and a meter's bar are. A meter keeps the room of half a grip at both ends, so the two line up when they stand side by side from the top. */
export const lengths = { md: 96, lg: 160 } as const satisfies Record<ValueSize, number>;

export type Orientation = "vertical" | "horizontal";
