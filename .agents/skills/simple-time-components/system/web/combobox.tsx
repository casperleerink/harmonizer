import {
  Combobox as Behavior,
  type ComboboxProps as BehaviorProps,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxInput,
  ComboboxItem,
  ComboboxItemIndicator,
  ComboboxList,
  ComboboxTrigger,
} from "@ui-sdk/react/combobox";
import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/react/field";
import { useState } from "react";
import { type FieldSize, menu, panel, select } from "../core";
import { Icon } from "./icon";

export type ComboboxProps<Value extends string> = Pick<BehaviorProps<Value>, "open" | "defaultOpen" | "onOpenChange" | "disabled" | "readOnly" | "required" | "name" | "form"> & {
  label: string;
  description?: string;
  error?: string;
  size?: FieldSize;
  placeholder?: string;
  /** What the list says when nothing in it matches what was typed. */
  empty?: string;
  options: readonly { value: Value; label: string; keywords?: readonly string[]; disabled?: boolean }[];
  value?: NoInfer<Value> | null;
  defaultValue?: NoInfer<Value> | null;
  onValueChange?: (value: Value) => void;
};

/** A select for a long list: typing in its box leaves the options that match. */
export const Combobox = <Value extends string>({
  label,
  description,
  error,
  size = "md",
  placeholder,
  empty = "No results",
  options,
  onValueChange,
  name,
  disabled,
  ...rest
}: ComboboxProps<Value>) => {
  const [box, setBox] = useState<HTMLElement | null>(null);
  return (
    <Field name={name} disabled={disabled} invalid={error ? true : undefined}>
      <FieldLabel>{label}</FieldLabel>
      <Behavior<Value>
        autoHighlight="always"
        onValueChange={(value) => {
          if (value !== null) onValueChange?.(value);
        }}
        {...rest}
      >
        <div ref={setBox} data-part="combobox-box" data-size={size}>
          <ComboboxInput data-part="label" placeholder={placeholder} />
          <ComboboxTrigger aria-label="Show options">
            <Icon name="down" />
          </ComboboxTrigger>
        </div>
        <ComboboxContent data-size={select.rows} anchor={box} sideOffset={panel.float.gap} alignOffset={-menu.pad}>
          <ComboboxEmpty>{empty}</ComboboxEmpty>
          <ComboboxList>
            {options.map((option) => (
              <ComboboxItem key={option.value} value={option.value} label={option.label} keywords={option.keywords && [...option.keywords]} disabled={option.disabled}>
                <span data-part="label">{option.label}</span>
                <ComboboxItemIndicator>
                  <Icon name="check" />
                </ComboboxItemIndicator>
              </ComboboxItem>
            ))}
          </ComboboxList>
        </ComboboxContent>
      </Behavior>
      {description && <FieldDescription>{description}</FieldDescription>}
      {error ? <FieldError match>{error}</FieldError> : <FieldError />}
    </Field>
  );
};
