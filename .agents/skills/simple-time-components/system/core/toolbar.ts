import type { ButtonVariant } from "./button";
import type { ToggleVariant } from "./choice";
import { boxed, type ControlSize } from "./control";
import type { Color, Space } from "./tokens";

/**
 * A row of controls that the keyboard enters once and then walks with the arrow keys.
 * Its controls share one size and are drawn in `variant` unless they are given their own, so the row stays quiet.
 * `gap` is between two of them, in points: enough that two that show their box, one pressed and one under the pointer, do not touch.
 */
export const toolbar = {
  variant: "ghost",
  gap: 4,
  separator: "border",
} as const satisfies { variant: ButtonVariant & ToggleVariant; gap: Space; separator: Color };

/**
 * The room a separator keeps on every side, in points: the room an icon has in its box.
 * So a separator takes the place of an icon button whose icon is a line. The line is as tall as an icon, and as far from the controls beside it as an icon would be.
 */
export const clearance = (size: ControlSize) => boxed(size).padX;
