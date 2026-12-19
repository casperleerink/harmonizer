import type { Color, Space } from "./tokens";

/**
 * A list whose rows can hold rows. A row that holds rows has an arrow in front of its name, which points down while the row is open.
 * What a row holds stands `indent` further in than the row itself.
 */
export const tree = { indent: 16, arrow: "textSecondary" } as const satisfies { indent: Space; arrow: Color };
