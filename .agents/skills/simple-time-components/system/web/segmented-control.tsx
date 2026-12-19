import { SegmentedControl as Behavior, SegmentedControlItem } from "@ui-sdk/react/segmented-control";
import { type ComponentProps, useId } from "react";
import type { Alike, ControlSize } from "../core";
import { useBar } from "./bar";
import { Icon } from "./icon";

export type SegmentedControlProps<Value extends string> = Omit<
  ComponentProps<typeof Behavior<Value>>,
  "className" | "style" | "children" | "aria-label" | "aria-labelledby" | "value" | "defaultValue" | "onValueChange"
> & {
  label: string;
  value?: NoInfer<Value>;
  defaultValue?: NoInfer<Value>;
  onValueChange?: (value: Value) => void;
  options: Alike<{ value: Value; label: string; disabled?: boolean }>;
  size?: ControlSize;
};

/** It shows its name above it, like a field. In a bar it takes the size of the bar and only says its name. */
export const SegmentedControl = <Value extends string>({ label, options, size, onValueChange, ...rest }: SegmentedControlProps<Value>) => {
  const bar = useBar();
  const caption = useId();
  const control = (
    <Behavior<Value>
      {...(bar ? { "aria-label": label } : { "aria-labelledby": caption })}
      data-size={size ?? bar?.size ?? "md"}
      onValueChange={(value) => value !== null && onValueChange?.(value)}
      {...rest}
    >
      {options.map((option) => (
        <SegmentedControlItem key={option.value} value={option.value} disabled={option.disabled}>
          {option.icon && <Icon name={option.icon} />}
          <span data-part="label">{option.label}</span>
        </SegmentedControlItem>
      ))}
    </Behavior>
  );
  return bar ? (
    control
  ) : (
    <div data-part="named">
      <span data-part="caption" id={caption}>
        {label}
      </span>
      {control}
    </div>
  );
};
