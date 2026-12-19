import type { Look } from "./control";
import type { Color, Radius, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * Rows one under another in the flow of a page: one of them is chosen, or each of them is pressed.
 * A row is quiet until the pointer is on it, and the chosen row is raised. Rows stand `gap` apart, so a chosen row and the one under the pointer stay two things.
 * A row keeps `padX` beside what it holds. In a card it reaches that far into the padding, so that its words stand in line with the name of the card.
 * A second line under the name says more about the row, and `meta` at its end is a fact about it, like a date, at least `trail` after the name.
 * A name that is too long for its row is cut short, it never goes on to a second line.
 */
export const list = {
  radius: "sm",
  padX: 8,
  padY: 6,
  gap: 2,
  inner: 8,
  trail: 16,
  row: { text: "text" },
  chosen: { fill: "raised", text: "text" },
  icon: "textSecondary",
  label: writing.body,
  description: writing.note,
  meta: writing.note,
} as const satisfies {
  radius: Radius;
  padX: Space;
  padY: Space;
  gap: Space;
  inner: Space;
  trail: Space;
  row: Look;
  chosen: Look;
  icon: Color;
  label: Words;
  description: Words;
  meta: Words;
};
