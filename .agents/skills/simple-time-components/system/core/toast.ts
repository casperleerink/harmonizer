import type { Color, Space } from "./tokens";
import { type Words, writing } from "./writing";

/**
 * A float in the corner of the window that says what just happened, and goes by itself after `duration` milliseconds.
 * Older ones wait behind the newest, each `peek` higher and `shrink` smaller, until the pointer is on the stack. Then they stand `gap` apart.
 * A toast about how something went starts with a dot in the colour of its tone.
 */
export const toast = {
  width: 356,
  margin: 16,
  padX: 14,
  padY: 12,
  gap: 12,
  duration: 5000,
  visible: 3,
  stack: { peek: 10, shrink: 0.05, gap: 8 },
  title: writing.heading,
  description: writing.note,
  dot: 6,
  tones: { success: "sound", warning: "hot", error: "danger" },
} as const satisfies {
  width: number;
  margin: Space;
  padX: Space;
  padY: Space;
  gap: Space;
  duration: number;
  visible: number;
  stack: { peek: Space; shrink: number; gap: Space };
  title: Words;
  description: Words;
  dot: number;
  tones: Record<string, Color>;
};

export type ToastTone = keyof typeof toast.tones;
