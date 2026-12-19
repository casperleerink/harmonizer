import { Tooltip as Behavior, TooltipContent, TooltipShortcut, TooltipTrigger } from "@ui-sdk/react/tooltip";
import type { ComponentProps, ReactElement } from "react";
import { panel, tooltip } from "../core";

export type TooltipProps = Pick<ComponentProps<typeof Behavior>, "shortcut" | "defaultOpen"> & Pick<ComponentProps<typeof TooltipContent>, "side"> & { label: string; children: ReactElement };

export const Tooltip = ({ label, shortcut, side, children, ...rest }: TooltipProps) => (
  <Behavior delay={tooltip.delay} shortcut={shortcut} {...rest}>
    <TooltipTrigger render={children} />
    <TooltipContent side={side} sideOffset={panel.float.gap}>
      {label}
      {shortcut && <TooltipShortcut />}
    </TooltipContent>
  </Behavior>
);
