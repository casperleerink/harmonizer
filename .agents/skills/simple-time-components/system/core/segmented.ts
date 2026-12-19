import type { Look } from "./control";
import type { Radius, Space, Weight } from "./tokens";

/** A track that holds one item per choice. `track.text` is the colour of the choices that are not taken, until the pointer is on one. */
export const segmented = {
  radius: "full",
  weight: "medium",
  inset: 2,
  gap: 2,
  track: { fill: "well", text: "textSecondary", edge: "ink" },
  checked: { fill: "raised", text: "text" },
} as const satisfies { radius: Radius; weight: Weight; inset: Space; gap: Space; track: Look; checked: Look };
