import type { ControlSize } from "./control";
import type { MenuSize } from "./menu";

/**
 * A dialog that finds a command by its name and runs it. It opens with `shortcut` from anywhere.
 * It hangs `top` from the top of the window, so the field stays where it is while the list under it gets longer and shorter.
 * The field is as high as a control of the size `field`. The rows are the rows of a menu, and the list scrolls once it is `list` high.
 */
export const command = { shortcut: "mod+k", width: 560, top: 96, field: "lg", rows: "md", list: 336 } as const satisfies {
  shortcut: string;
  width: number;
  top: number;
  field: ControlSize;
  rows: MenuSize;
  list: number;
};
