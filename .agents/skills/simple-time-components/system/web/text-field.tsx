import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/react/field";
import { Input, InputGroup } from "@ui-sdk/react/input";
import type { ComponentProps } from "react";
import type { FieldSize, IconName } from "../core";
import { Icon } from "./icon";

export type TextFieldProps = Omit<ComponentProps<typeof Input>, "className" | "style" | "children" | "render" | "size"> & {
  label: string;
  description?: string;
  error?: string;
  size?: FieldSize;
  leading?: IconName;
};

export const TextField = ({ label, description, error, size = "md", leading, name, disabled, ...rest }: TextFieldProps) => (
  <Field name={name} disabled={disabled} invalid={error ? true : undefined}>
    <FieldLabel>{label}</FieldLabel>
    <InputGroup data-size={size}>
      {leading && <Icon name={leading} />}
      <Input data-part="label" {...rest} />
    </InputGroup>
    {description && <FieldDescription>{description}</FieldDescription>}
    {error ? <FieldError match>{error}</FieldError> : <FieldError />}
  </Field>
);
