import type { Space } from "./tokens";
import { valueControl } from "./value-control";
import { type Words, writing } from "./writing";

/**
 * A value that is only shown, under its name. Small, it is written like the name and the value of a knob, so it can stand among controls.
 * Large, the figure is what the card is about, and a note can stand under it.
 */
export const readout = {
  gap: valueControl.gap,
  label: writing.caption,
  note: writing.note,
  sizes: { md: writing.value, lg: writing.display },
} as const satisfies { gap: Space; label: Words; note: Words; sizes: Record<string, Words> };

export type ReadoutSize = keyof typeof readout.sizes;
