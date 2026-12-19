import { Checkbox as CheckboxBehavior, CheckboxIndicator } from "@ui-sdk/react/checkbox";
import { Radio, RadioGroup as RadioGroupBehavior, RadioIndicator } from "@ui-sdk/react/radio";
import { Switch as SwitchBehavior, SwitchThumb } from "@ui-sdk/react/switch";
import { type ComponentProps, type ReactElement, useId } from "react";
import { Icon } from "./icon";

type Held = "checked" | "defaultChecked" | "disabled" | "readOnly" | "required" | "name" | "value" | "form";
type Said = { label: string; description?: string; onCheckedChange?: (checked: boolean) => void };
type Named = { "aria-labelledby": string; "aria-describedby": string | undefined };

/** A mark with its name beside it, and under the name what it means, if that needs saying. */
const Choice = ({ label, description, mark }: Said & { mark: (named: Named) => ReactElement }) => {
  const [name, meaning] = [useId(), useId()];
  return (
    // biome-ignore lint/a11y/noLabelWithoutControl: the mark is the control
    <label data-part="choice">
      {mark({ "aria-labelledby": name, "aria-describedby": description && meaning })}
      <span data-part="words">
        <span data-part="label" id={name}>
          {label}
        </span>
        {description && (
          <span data-part="description" id={meaning}>
            {description}
          </span>
        )}
      </span>
    </label>
  );
};

export type CheckboxProps = Pick<ComponentProps<typeof CheckboxBehavior>, Held> & Said;

export const Checkbox = ({ label, description, onCheckedChange, ...rest }: CheckboxProps) => (
  <Choice
    label={label}
    description={description}
    mark={(named) => (
      <CheckboxBehavior onCheckedChange={(checked) => onCheckedChange?.(checked === true)} {...named} {...rest}>
        <CheckboxIndicator>{(state) => <Icon name={state.indeterminate ? "minus" : "check"} />}</CheckboxIndicator>
      </CheckboxBehavior>
    )}
  />
);

export type SwitchProps = Pick<ComponentProps<typeof SwitchBehavior>, Held> & Said;

export const Switch = ({ label, description, onCheckedChange, ...rest }: SwitchProps) => (
  <Choice
    label={label}
    description={description}
    mark={(named) => (
      <SwitchBehavior onCheckedChange={(checked) => onCheckedChange?.(checked === true)} {...named} {...rest}>
        <SwitchThumb />
      </SwitchBehavior>
    )}
  />
);

export type RadioGroupProps<Value extends string> = Pick<ComponentProps<typeof RadioGroupBehavior<Value>>, "disabled" | "readOnly" | "required" | "name" | "form"> & {
  label: string;
  value?: NoInfer<Value>;
  defaultValue?: NoInfer<Value>;
  onValueChange?: (value: Value) => void;
  options: readonly { value: Value; label: string; disabled?: boolean }[];
};

export const RadioGroup = <Value extends string>({ label, options, onValueChange, ...rest }: RadioGroupProps<Value>) => {
  const caption = useId();
  return (
    <RadioGroupBehavior<Value> data-part="choices" aria-labelledby={caption} onValueChange={(value) => value !== null && onValueChange?.(value)} {...rest}>
      <span data-part="caption" id={caption}>
        {label}
      </span>
      {options.map((option) => (
        // biome-ignore lint/a11y/noLabelWithoutControl: the radio is the control
        <label key={option.value} data-part="choice">
          <Radio value={option.value} disabled={option.disabled}>
            <RadioIndicator />
          </Radio>
          <span data-part="label">{option.label}</span>
        </label>
      ))}
    </RadioGroupBehavior>
  );
};
