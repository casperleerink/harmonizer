import { Toolbar as Behavior, ToolbarSeparator as Line } from "@ui-sdk/react/toolbar";
import type { ComponentProps, ReactNode } from "react";
import type { ControlSize } from "../core";
import { Bar, useBar } from "./bar";

export type ToolbarProps = Pick<ComponentProps<typeof Behavior>, "orientation"> & { label: string; size?: ControlSize; children: ReactNode };

/** In the head of a card it takes the size of the head. */
export const Toolbar = ({ label, size, children, ...rest }: ToolbarProps) => {
  const around = useBar();
  const taken = size ?? around?.size ?? "md";
  return (
    <Behavior aria-label={label} data-size={taken} {...rest}>
      <Bar size={taken} toolbar>
        {children}
      </Bar>
    </Behavior>
  );
};

export const ToolbarSeparator = () => <Line />;
