import type { ControlSize, Look } from "./control";
import type { Color, Radius, Space, Weight } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * A field is a box that is typed in, under its name. A line under the box says more about it, or what is wrong with what was typed.
 * A text area takes several lines. It is `rows` lines high until the text needs more, then it grows with the text up to `most` lines, and after that it scrolls.
 * A number field takes a number. `suffix` is what the number counts, at the end of the box and quieter than the number.
 * The two buttons at its end step the number. They sit `inset` inside the box, and are drawn in `step`.
 * The name of a number field is dragged sideways to change the number without typing: `scrub` points of travel for one step.
 */
export const field = {
  gap: 6,
  minWidth: 160,
  label: writing.caption,
  description: { ...writing.note, color: "textMuted" },
  error: { ...writing.note, color: "danger" },
  input: {
    sizes: ["md", "lg"],
    radius: "md",
    weight: "regular",
    placeholder: "textMuted",
    icon: "textSecondary",
    looks: {
      valid: { fill: "well", text: "text", edge: "ink" },
      invalid: { fill: "well", text: "text", edge: "danger" },
    },
  },
  area: { size: "md", rows: 3, most: 8 },
  number: { inset: 4, scrub: 4, suffix: "textSecondary", step: { text: "textSecondary" } },
} as const satisfies {
  gap: Space;
  minWidth: number;
  label: Words;
  description: Words;
  error: Words;
  input: { sizes: readonly ControlSize[]; radius: Radius; weight: Weight; placeholder: Color; icon: Color; looks: Record<"valid" | "invalid", Look> };
  area: { size: ControlSize; rows: number; most: number };
  number: { inset: Space; scrub: number; suffix: Color; step: Look };
};

export type FieldSize = (typeof field.input.sizes)[number];
