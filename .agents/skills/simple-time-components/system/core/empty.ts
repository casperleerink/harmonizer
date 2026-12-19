import type { Color, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * What a place says when it holds nothing: what is missing, then in a line why or what to do, then at most one button that does it.
 * It stands in the middle of its place with `pad` around it and `gap` between its parts, and its words are no wider than `maxWidth`, so the lines stay short.
 * An icon above the words is quiet, in `tone`, and `icon` points big.
 */
export const empty = {
  gap: 12,
  pad: 24,
  maxWidth: 280,
  icon: 24,
  tone: "textMuted",
  title: writing.heading,
  description: writing.quiet,
} as const satisfies { gap: Space; pad: Space; maxWidth: number; icon: number; tone: Color; title: Words; description: Words };
