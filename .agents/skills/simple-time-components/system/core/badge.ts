import type { Look } from "./control";
import { toast } from "./toast";
import type { Color, Radius, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * A word or a count on a thing: the state it is in, or how many it holds. It says something and is never pressed.
 * It is a small quiet pill, so it does not compete with the thing it is on. A count alone is a circle.
 * In the head of a card it stands on the line of the card's name and ends where what the card holds ends: it has a fill, so it is not moved to the side as a quiet button is.
 * With a tone it starts with a dot in the colour of that tone, as a toast does. The colour is on the dot and never on the pill.
 */
export const badge = {
  height: 20,
  padX: 6,
  labelPad: 2,
  gap: 2,
  radius: "full",
  look: { fill: "raised", text: "textSecondary" },
  words: writing.caption,
  dot: toast.dot,
  tones: toast.tones,
} as const satisfies { height: number; padX: Space; labelPad: Space; gap: Space; radius: Radius; look: Look; words: Words; dot: number; tones: Record<string, Color> };

export type BadgeTone = keyof typeof badge.tones;
