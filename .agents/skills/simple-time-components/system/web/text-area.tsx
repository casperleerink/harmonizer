import { Field, FieldDescription, FieldError, FieldLabel } from "@ui-sdk/react/field";
import { Textarea } from "@ui-sdk/react/textarea";
import type { ComponentProps, CSSProperties } from "react";
import { field } from "../core";

export type TextAreaProps = Omit<ComponentProps<typeof Textarea>, "className" | "style" | "children" | "render" | "autoResize" | "rows" | "cols"> & {
  label: string;
  description?: string;
  error?: string;
  /** How many lines high it is while the text needs no more. */
  rows?: number;
};

/** Several lines of typed text. It grows with the text, and scrolls once it has grown as far as it goes. */
export const TextArea = ({ label, description, error, rows = field.area.rows, name, disabled, ...rest }: TextAreaProps) => (
  <Field name={name} disabled={disabled} invalid={error ? true : undefined}>
    <FieldLabel>{label}</FieldLabel>
    <Textarea autoResize style={{ "--rows": rows } as CSSProperties} {...rest} />
    {description && <FieldDescription>{description}</FieldDescription>}
    {error ? <FieldError match>{error}</FieldError> : <FieldError />}
  </Field>
);
