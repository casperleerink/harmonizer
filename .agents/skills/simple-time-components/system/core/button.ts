import type { Look } from "./control";
import type { Radius, Weight } from "./tokens";

export const button = {
  radius: "full",
  weight: "medium",
  variants: {
    primary: { fill: "ink", text: "onInk" },
    secondary: { fill: "raised", text: "text" },
    ghost: { text: "text" },
    danger: { text: "danger" },
  },
} as const satisfies { radius: Radius; weight: Weight; variants: Record<string, Look> };

export type ButtonVariant = keyof typeof button.variants;
