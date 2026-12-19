import { type Box, boxed, type ControlSize, control, type Look } from "./control";
import { type Color, type Radius, type Space, text, type Weight } from "./tokens";

/**
 * Tabs switch what is shown in one place. They stand `stand` off a rule that parts them from what they show, and a `line` of ink on that rule marks the tab that is open.
 * A tab is a boxed control. Like a choice in a segmented control it is quiet, in `rest`, until it is open or the pointer is on it.
 * `gap` is between two tabs, and `panelGap` between the rule and what is shown. Under keyboard focus, the line around what is shown stands `stand` off it too. Sizes in points.
 */
export const tabs = {
  sizes: ["sm", "md"],
  radius: "sm",
  weight: "medium",
  gap: 2,
  stand: 4,
  line: 2,
  panelGap: 16,
  rest: { text: "textSecondary" },
  open: { text: "text" },
  rule: "border",
  mark: "ink",
} as const satisfies {
  sizes: readonly ControlSize[];
  radius: Radius;
  weight: Weight;
  gap: Space;
  stand: Space;
  line: number;
  panelGap: Space;
  rest: Look;
  open: Look;
  rule: Color;
  mark: Color;
};

export type TabsSize = (typeof tabs.sizes)[number];

/** The box of a tab. Its icon goes with its name and does not stand for it, so it is no bigger than the text. */
export const tabBox = (size: TabsSize): Box => boxed(size, text[control.sizes[size].text].size);
