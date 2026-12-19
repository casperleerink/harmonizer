import { Toggle as Behavior } from "@ui-sdk/react/toggle";
import type { ComponentProps, ReactNode } from "react";
import type { ControlSize, IconName, ToggleVariant } from "../core";
import { useBar } from "./bar";
import { Icon } from "./icon";
import { Tooltip } from "./tooltip";

type Shared = Pick<ComponentProps<typeof Behavior>, "defaultPressed" | "onPressedChange" | "disabled"> & {
  pressed?: boolean;
  variant?: ToggleVariant;
  size?: ControlSize;
};

/** In a bar a toggle takes its size and its quiet look. */
const Drawn = ({ variant, size, ...rest }: Shared & { children: ReactNode; "data-icon-only"?: ""; "aria-label"?: string }) => {
  const bar = useBar();
  return <Behavior data-variant={variant ?? bar?.variant ?? "secondary"} data-size={size ?? bar?.size ?? "md"} {...rest} />;
};

export type ToggleProps = Shared & { leading?: IconName; children: string };

export const Toggle = ({ leading, children, ...rest }: ToggleProps) => (
  <Drawn {...rest}>
    {leading && <Icon name={leading} />}
    <span data-part="label">{children}</span>
  </Drawn>
);

export type IconToggleProps = Shared & { icon: IconName; label: string; shortcut?: string };

export const IconToggle = ({ icon, label, shortcut, ...rest }: IconToggleProps) => (
  <Tooltip label={label} shortcut={shortcut}>
    <Drawn data-icon-only="" aria-label={label} {...rest}>
      <Icon name={icon} />
    </Drawn>
  </Tooltip>
);
