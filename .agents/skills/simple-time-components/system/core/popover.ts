import type { Space } from "./tokens";
import { type Words, writing } from "./writing";

/** A float that holds controls of its own. */
export const popover = { pad: 12, gap: 12, maxWidth: 320, title: writing.heading } as const satisfies { pad: Space; gap: Space; maxWidth: number; title: Words };
