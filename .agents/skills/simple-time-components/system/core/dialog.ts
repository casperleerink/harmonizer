import { actions } from "./panel";
import type { Color, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * A float in the middle of the window that takes the page over until it is answered. The page behind it dims.
 * `margin` is the least it keeps from the edge of the window. Sizes in points.
 * Its close button sits in the corner but comes last, so that opening it puts the keyboard on its first field or its first answer.
 */
export const dialog = {
  width: 440,
  margin: 24,
  pad: 24,
  gap: 16,
  title: writing.title,
  description: writing.quiet,
  actions,
  backdrop: { color: "well", alpha: 0.6 },
} as const satisfies {
  width: number;
  margin: Space;
  pad: Space;
  gap: Space;
  title: Words;
  description: Words;
  actions: { gap: Space };
  backdrop: { color: Color; alpha: number };
};
