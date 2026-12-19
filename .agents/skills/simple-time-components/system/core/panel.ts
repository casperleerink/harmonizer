import type { ControlSize, Look } from "./control";
import type { Gap } from "./layout";
import { type Color, type Ground, type Radius, radius, type Space } from "./tokens";
import { type Words, writing } from "./writing";

/** A panel is itself a ground, so what is readable on the page is readable on it. */
type Fill = Look & { fill: Ground };

/** The buttons that answer a panel stand in a row at its end, `gap` apart, the main one last. */
export const actions = { gap: 8 } as const satisfies { gap: Space };

/**
 * A panel is a surface with one corner. A card lies on the frame.
 * A card has a head, with its name and what acts on the whole card, then what it holds, then the buttons that answer it.
 * The head is `gap` above what the card holds. It is as high as a control of the size `head`, and what acts on the card has that size and the quiet look of a toolbar, so the names of cards side by side stand in line.
 * What acts on the card ends where what the card holds ends: an icon that is the last of it has its own edge there, not the edge of its button.
 * The capitals of the name stand `pad` from the top of the card, as its first letter stands `pad` from the side: the room is measured to the letters, not to the line they are in.
 * What a card holds stands `body` apart.
 * A group is a part of what a card holds, with a name of its own `group.gap` above it. The name is quieter than the name of the card.
 * A float hangs over the page, `gap` away from what opened it, so it also has a line around it and a shadow under it.
 */
export const panel = {
  radius: "lg",
  card: {
    look: { fill: "surface", text: "text" },
    pad: 16,
    gap: 12,
    body: "md",
    head: "sm",
    title: writing.heading,
    description: writing.note,
    divider: "border",
    group: { gap: 8, title: { ...writing.heading, color: "textSecondary" } },
  },
  float: {
    look: { fill: "surface", text: "text", edge: "ink" },
    gap: 4,
    shadow: {
      color: "well",
      layers: [
        { y: 2, blur: 6, alpha: 0.4 },
        { y: 12, blur: 32, alpha: 0.5 },
      ],
    },
  },
} as const satisfies {
  radius: Radius;
  card: { look: Fill; pad: Space; gap: Space; body: Gap; head: ControlSize; title: Words; description: Words; divider: Color; group: { gap: Space; title: Words } };
  float: { look: Fill & { edge: Color }; gap: Space; shadow: { color: Color; layers: readonly { y: number; blur: number; alpha: number }[] } };
};

/** The corner of what sits `pad` inside a panel, so that the two corners share one centre. */
export const within = (pad: Space) => Math.max(0, radius[panel.radius] - pad);
