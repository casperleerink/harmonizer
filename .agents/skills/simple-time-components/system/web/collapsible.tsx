import { Collapsible as Behavior, CollapsiblePanel, CollapsibleTrigger } from "@ui-sdk/react/collapsible";
import type { ComponentProps, ReactNode } from "react";
import { Icon } from "./icon";

export type CollapsibleProps = Pick<ComponentProps<typeof Behavior>, "open" | "defaultOpen" | "disabled"> & {
  title: string;
  onOpenChange?: (open: boolean) => void;
  children: ReactNode;
};

/** A part of a page under a name of its own, like a group in a card, that folds away when its name is pressed. */
export const Collapsible = ({ title, onOpenChange, children, ...rest }: CollapsibleProps) => (
  <Behavior onOpenChange={(open) => onOpenChange?.(open)} {...rest}>
    <h4 data-part="collapsible-head">
      <CollapsibleTrigger>
        <span data-part="label">{title}</span>
        <Icon name="down" />
      </CollapsibleTrigger>
    </h4>
    <CollapsiblePanel>
      <div data-part="collapsible-body">{children}</div>
    </CollapsiblePanel>
  </Behavior>
);
