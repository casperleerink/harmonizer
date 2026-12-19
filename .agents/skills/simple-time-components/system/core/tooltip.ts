import type { Color, Space } from "./tokens";
import { type Words, writing } from "./writing";

/** A float that names what the pointer rests on, after `delay` milliseconds. */
export const tooltip = {
  padX: 10,
  padY: 4,
  gap: 6,
  maxWidth: 240,
  delay: 500,
  words: writing.value,
  shortcut: "textSecondary",
} as const satisfies { padX: Space; padY: Space; gap: Space; maxWidth: number; delay: number; words: Words; shortcut: Color };
