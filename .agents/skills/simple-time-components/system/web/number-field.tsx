import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/react/field";
import { createNumberInputController, NumberInput, NumberInputControl, NumberInputDecrement, NumberInputGroup, NumberInputIncrement, NumberInputScrubArea } from "@ui-sdk/react/number-input";
import { type ComponentProps, useState } from "react";
import { type FieldSize, field } from "../core";
import { Icon } from "./icon";

export type NumberFieldProps = Pick<ComponentProps<typeof NumberInput>, "min" | "max" | "step" | "disabled" | "readOnly" | "required" | "name" | "form"> & {
  label: string;
  description?: string;
  error?: string;
  size?: FieldSize;
  /** What the number counts, like BPM or ms. */
  suffix?: string;
  /** The number, or null while the field is empty. */
  value?: number | null;
  defaultValue?: number | null;
  onValueChange?: (value: number | null) => void;
  /** When typing is done, a key or a button is let go, or a drag ends: the moment to save. */
  onValueCommit?: (value: number | null) => void;
};

/** A number that is typed, stepped with the arrow keys or the buttons, or changed by dragging its name sideways. */
export const NumberField = ({ label, description, error, size = "md", suffix, name, disabled, onValueChange, onValueCommit, ...rest }: NumberFieldProps) => {
  const [controller] = useState(createNumberInputController);
  return (
    <Field name={name} disabled={disabled} invalid={error ? true : undefined}>
      <NumberInputScrubArea controller={controller} pixelsPerStep={field.number.scrub}>
        <FieldLabel>{label}</FieldLabel>
      </NumberInputScrubArea>
      <NumberInput controller={controller} onValueChange={(value) => onValueChange?.(value)} onValueCommit={(value) => onValueCommit?.(value)} {...rest}>
        <NumberInputGroup data-size={size}>
          <NumberInputControl data-part="label" />
          {suffix && <span data-part="suffix">{suffix}</span>}
          <NumberInputDecrement aria-label="Decrease">
            <Icon name="minus" />
          </NumberInputDecrement>
          <NumberInputIncrement aria-label="Increase">
            <Icon name="plus" />
          </NumberInputIncrement>
        </NumberInputGroup>
      </NumberInput>
      {description && <FieldDescription>{description}</FieldDescription>}
      {error ? <FieldError match>{error}</FieldError> : <FieldError />}
    </Field>
  );
};
