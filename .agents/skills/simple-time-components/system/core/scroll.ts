import type { Color, Space } from "./tokens";

/**
 * What is too long for its place scrolls. A thin thumb shows at its edge while the pointer is over it or while it moves, and is brighter while it is held. What scrolls keeps the room of the thumb free, so the thumb never lies over it.
 * Where there is more to see, what scrolls fades out over `fade` towards that edge. `sizes` is how high it gets before it scrolls. Sizes in points.
 */
export const scroll = {
  thumb: 4,
  inset: 2,
  fade: 16,
  rest: "textMuted",
  held: "textSecondary",
  sizes: { sm: 160, md: 240, lg: 400 },
} as const satisfies { thumb: Space; inset: Space; fade: Space; rest: Color; held: Color; sizes: Record<string, number> };

export type ScrollSize = keyof typeof scroll.sizes;
