import { type Color, font, type Space, type Text, text } from "./tokens";

/** How a control is painted: its fill, the colour of its text and icons, and the line around it. */
export type Look = { fill?: Color; text: Color; edge?: Color };

/** The measures of one control, in points. */
export type Box = { height: number; padX: number; gap: number; labelPad: number; text: Text; icon: number };

type Size = { height: number; padX: Space; gap: Space; labelPad: Space; text: Text; icon: number };

/**
 * What every control shares. `padX` is from the edge to an icon, or to the padding that text carries itself, `labelPad`.
 * So an icon sits closer to the edge than text does.
 */
export const control = {
  sizes: {
    sm: { height: 24, padX: 6, gap: 2, labelPad: 2, text: "xs", icon: 14 },
    md: { height: 32, padX: 10, gap: 4, labelPad: 2, text: "sm", icon: 16 },
    lg: { height: 40, padX: 14, gap: 6, labelPad: 2, text: "sm", icon: 16 },
  },
} as const satisfies { sizes: Record<string, Size> };

export type ControlSize = keyof typeof control.sizes;

/** A control that sits `inset` inside another one, so that its content lines up as if the two were one control. */
export const nested = (size: ControlSize, inset: Space): Box => {
  const outer = control.sizes[size];
  return { ...outer, height: outer.height - 2 * inset, padX: outer.padX - inset };
};

/**
 * A box, unlike a pill, leaves the same space beside its content as above and below it: around an icon, and around the capitals of its text.
 * `icon` is the size of its icon, if that is not the size the control has for one.
 */
export const boxed = (size: ControlSize, icon: number = control.sizes[size].icon): Box => {
  const outer = control.sizes[size];
  const points = text[outer.text].size;
  const padX = (outer.height - icon) / 2;
  return { ...outer, icon, padX, labelPad: Math.round((outer.height - font.capHeight * points) / 2 - font.bearing * points - padX) };
};
