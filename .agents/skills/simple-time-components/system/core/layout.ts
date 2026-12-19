import type { Space } from "./tokens";

/** How far apart things stand that an app lays out itself, in points. */
export const gaps = { xs: 4, sm: 8, md: 16, lg: 24 } as const satisfies Record<string, Space>;

export type Gap = keyof typeof gaps;
