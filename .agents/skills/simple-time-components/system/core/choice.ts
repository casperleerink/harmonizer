import type { Look } from "./control";
import { field } from "./field";
import type { Radius, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * A control that is on or off. Off, it is a well with a line around it. On, it is ink, like the primary button.
 * Its mark is as large as an icon, so a check lines up with the icons around it. What it means, if that needs saying, stands under its name. Sizes in points.
 */
export const choice = {
  off: { fill: "well", text: "textSecondary", edge: "ink" },
  on: { fill: "ink", text: "onInk" },
  label: writing.body,
  description: field.description,
  gap: 8,
  mark: 16,
  checkbox: { radius: "sm", check: 12, stroke: 3 },
  radio: { dot: 6 },
  switch: { width: 28, inset: 2 },
  group: { gap: 6 },
} as const satisfies {
  off: Look;
  on: Look;
  label: Words;
  description: Words;
  gap: Space;
  mark: number;
  checkbox: { radius: Radius; check: number; stroke: number };
  radio: { dot: number };
  switch: { width: number; inset: Space };
  group: { gap: Space };
};

/** A button that stays pressed. Not pressed it is one of the quiet buttons; pressed it is on. */
export const toggle = { variants: ["secondary", "ghost"], pressed: choice.on } as const;

export type ToggleVariant = (typeof toggle.variants)[number];
