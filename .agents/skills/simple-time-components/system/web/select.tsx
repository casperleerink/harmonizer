import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/react/field";
import {
  Select as Behavior,
  type SelectProps as BehaviorProps,
  SelectContent,
  SelectItem,
  SelectItemIcon,
  SelectItemIndicator,
  SelectTrigger,
  SelectValue,
  SelectValueIcon,
} from "@ui-sdk/react/select";
import { type FieldSize, type IconName, menu, panel, select } from "../core";
import { Icon } from "./icon";

export type SelectProps<Value extends string> = Pick<BehaviorProps<Value>, "open" | "defaultOpen" | "onOpenChange" | "placeholder" | "disabled" | "readOnly" | "required" | "name" | "form"> & {
  label: string;
  description?: string;
  error?: string;
  size?: FieldSize;
  options: readonly { value: Value; label: string; icon?: IconName; disabled?: boolean }[];
  value?: NoInfer<Value> | null;
  defaultValue?: NoInfer<Value> | null;
  onValueChange?: (value: Value) => void;
};

export const Select = <Value extends string>({ label, description, error, size = "md", options, onValueChange, name, disabled, ...rest }: SelectProps<Value>) => {
  const inset = options.some((option) => option.icon) ? "" : undefined;
  return (
    <Field name={name} disabled={disabled} invalid={error ? true : undefined}>
      <FieldLabel>{label}</FieldLabel>
      <Behavior<Value>
        items={options.map((option) => ({ value: option.value, label: option.label, disabled: option.disabled }))}
        onValueChange={(value) => {
          if (value !== null) onValueChange?.(value);
        }}
        {...rest}
      >
        <SelectTrigger data-size={size} data-inset={inset}>
          <SelectValueIcon />
          <SelectValue data-part="label" />
          <Icon name="down" />
        </SelectTrigger>
        <SelectContent data-size={select.rows} sideOffset={panel.float.gap} alignOffset={-menu.pad}>
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value} disabled={option.disabled} data-inset={option.icon ? undefined : inset}>
              {option.icon && (
                <SelectItemIcon>
                  <Icon name={option.icon} />
                </SelectItemIcon>
              )}
              <span data-part="label">{option.label}</span>
              <SelectItemIndicator>
                <Icon name="check" />
              </SelectItemIndicator>
            </SelectItem>
          ))}
        </SelectContent>
      </Behavior>
      {description && <FieldDescription>{description}</FieldDescription>}
      {error ? <FieldError match>{error}</FieldError> : <FieldError />}
    </Field>
  );
};
