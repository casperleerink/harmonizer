import { Button as Behavior } from "@ui-sdk/react/button";
import { ToolbarButton } from "@ui-sdk/react/toolbar";
import type { ComponentProps, ReactNode } from "react";
import type { ButtonVariant, ControlSize, IconName } from "../core";
import { useBar } from "./bar";
import { Icon } from "./icon";
import { Tooltip } from "./tooltip";

type Shared = Omit<ComponentProps<typeof Behavior>, "className" | "style" | "children" | "render"> & {
  variant?: ButtonVariant;
  size?: ControlSize;
};

type Drawn = Shared & { children: ReactNode; "data-icon-only"?: ""; "aria-label"?: string };

/** In a bar a button takes its size and its quiet look, and in a toolbar it is drawn as a toolbar's button so the arrow keys reach it. */
const Drawn = ({ variant, size, ...rest }: Drawn) => {
  const bar = useBar();
  const look = { "data-variant": variant ?? bar?.variant ?? "secondary", "data-size": size ?? bar?.size ?? "md" };
  return bar?.toolbar ? <Behavior {...look} focusableWhenDisabled {...rest} render={<ToolbarButton />} /> : <Behavior {...look} {...rest} />;
};

export type ButtonProps = Shared & { leading?: IconName; trailing?: IconName; children: string };

export const Button = ({ leading, trailing, children, ...rest }: ButtonProps) => (
  <Drawn {...rest}>
    {leading && <Icon name={leading} />}
    <span data-part="label">{children}</span>
    {trailing && <Icon name={trailing} />}
  </Drawn>
);

export type IconButtonProps = Shared & { icon: IconName; label: string; shortcut?: string };

/** A button with only an icon shows its name while the pointer rests on it. */
export const IconButton = ({ icon, label, shortcut, ...rest }: IconButtonProps) => (
  <Tooltip label={label} shortcut={shortcut}>
    <Drawn data-icon-only="" aria-label={label} {...rest}>
      <Icon name={icon} />
    </Drawn>
  </Tooltip>
);
