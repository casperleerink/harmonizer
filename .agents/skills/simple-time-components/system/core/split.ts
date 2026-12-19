import type { Gap } from "./layout";
import type { Color } from "./tokens";

/**
 * Parts of a window side by side, or one over another, each with a share of the room. The gap between two of them is a handle that is dragged to give one of them more room.
 * The handle shows nothing until the pointer is on it. Then a line `line` thick lies along its middle, and it is at full strength while it is dragged or under keyboard focus.
 * An arrow key moves the handle by `step` percent of the whole, and with Shift by `largeStep`. A part never gets smaller than its least size.
 * A part that can fold away closes when the handle is dragged past half of that least size, on Enter, and on a double press on the handle. Sizes in points.
 */
export const split = { gap: "sm", line: 2, step: 2, largeStep: 10, mark: "ink" } as const satisfies { gap: Gap; line: number; step: number; largeStep: number; mark: Color };

/** How big a part is: a share of the whole in percent, or a fixed length in points. */
export type SplitSize = number | `${number}px`;
