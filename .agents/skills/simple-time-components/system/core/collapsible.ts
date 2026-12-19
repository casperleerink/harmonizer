import type { ControlSize } from "./control";
import { panel } from "./panel";
import type { Color, Space } from "./tokens";
import type { Words } from "./writing";

/**
 * A part of a page that folds away under its name. The name is written like the name of a group in a card and starts where that would start: the arrow stands at the end of the row.
 * The arrow points down while the part is closed, and up while it is open. The name is quiet until the pointer is on the row, then it has the colour in `lit`.
 * The row is as high as a control of the size `head`, and what the part holds starts `gap` under it. That comes and goes at the height it takes, in the time of `motion.slide`.
 */
export const collapsible = {
  head: "sm",
  gap: panel.card.group.gap,
  title: panel.card.group.title,
  lit: "text",
  arrow: "textSecondary",
} as const satisfies { head: ControlSize; gap: Space; title: Words; lit: Color; arrow: Color };
