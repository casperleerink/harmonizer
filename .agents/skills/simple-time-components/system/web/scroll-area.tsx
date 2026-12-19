import { ScrollArea as Behavior, ScrollAreaContent, ScrollAreaScrollbar, ScrollAreaThumb, ScrollAreaViewport } from "@ui-sdk/react/scroll-area";
import type { ReactNode } from "react";
import type { ScrollSize } from "../core";

export type ScrollAreaProps = { label: string; size?: ScrollSize; children: ReactNode };

/** What it holds scrolls up and down once it is higher than `size`. */
export const ScrollArea = ({ label, size = "md", children }: ScrollAreaProps) => (
  <Behavior data-size={size}>
    <ScrollAreaViewport role="region" aria-label={label}>
      <ScrollAreaContent>{children}</ScrollAreaContent>
    </ScrollAreaViewport>
    <ScrollAreaScrollbar>
      <ScrollAreaThumb />
    </ScrollAreaScrollbar>
  </Behavior>
);
