import { Popover as Behavior, PopoverContent, PopoverTitle, PopoverTrigger } from "@ui-sdk/react/popover";
import type { ComponentProps, ReactElement, ReactNode } from "react";
import { panel } from "../core";

export type PopoverProps = Pick<ComponentProps<typeof Behavior>, "open" | "defaultOpen" | "onOpenChange"> &
  Pick<ComponentProps<typeof PopoverContent>, "side" | "align"> & { trigger: ReactElement; title: string; children: ReactNode };

export const Popover = ({ trigger, title, side, align, children, ...rest }: PopoverProps) => (
  <Behavior {...rest}>
    <PopoverTrigger render={trigger} />
    <PopoverContent side={side} align={align} sideOffset={panel.float.gap}>
      <PopoverTitle>{title}</PopoverTitle>
      {children}
    </PopoverContent>
  </Behavior>
);
