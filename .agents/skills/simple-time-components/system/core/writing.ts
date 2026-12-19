import type { Color, Text, Weight } from "./tokens";

/** A line of text: its size, its weight and its colour. */
export type Words = { text: Text; weight: Weight; color: Color };

/** The kinds of text there are. Every text in the system is one of them, or one of them in another colour. */
export const writing = {
  display: { text: "2xl", weight: "semibold", color: "text" },
  title: { text: "base", weight: "semibold", color: "text" },
  heading: { text: "sm", weight: "medium", color: "text" },
  body: { text: "sm", weight: "regular", color: "text" },
  quiet: { text: "sm", weight: "regular", color: "textSecondary" },
  caption: { text: "xs", weight: "medium", color: "textSecondary" },
  value: { text: "xs", weight: "medium", color: "text" },
  note: { text: "xs", weight: "regular", color: "textSecondary" },
} as const satisfies Record<string, Words>;

export type Writing = keyof typeof writing;
