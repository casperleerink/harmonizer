import type { ReactNode } from "react";
import { type Gap, type ReadoutSize, read, type Unit, type Writing } from "../core";

type Laid = { gap?: Gap; children: ReactNode };

export type StackProps = Laid & { align?: "stretch" | "start" | "center" | "end" };

/** Things one under another. */
export const Stack = ({ gap = "md", align = "stretch", children }: StackProps) => (
  <div data-part="stack" data-gap={gap} data-align={align}>
    {children}
  </div>
);

export type RowProps = Laid & {
  align?: "start" | "center" | "end" | "stretch";
  justify?: "start" | "center" | "end" | "between";
  /** Each thing in the row takes an equal share of its width, like columns. */
  equal?: boolean;
};

/**
 * Things side by side. They go on to a next line when the row is too narrow for them.
 * What has no width of its own takes the room that is left: a field, a fader or a meter that lies across, and what is put in a `Grow`.
 */
export const Row = ({ gap = "md", align = "center", justify = "start", equal, children }: RowProps) => (
  <div data-part="row" data-gap={gap} data-align={align} data-justify={justify} data-equal={equal ? "" : undefined}>
    {children}
  </div>
);

/** In a row, what is in it takes the room that the others leave, like a field does. */
export const Grow = ({ children }: { children: ReactNode }) => <div data-part="grow">{children}</div>;

/** A line between two parts: across a stack or a card, and upright in a row. */
export const Divider = () => <hr data-part="divider" />;

export type TextProps = { kind?: Writing; children: string | number | readonly (string | number)[] };

export const Text = ({ kind = "body", children }: TextProps) => (
  <p data-part="text" data-kind={kind}>
    {children}
  </p>
);

export type ReadoutProps = { label: string; note?: string; size?: ReadoutSize } & ({ value: number; unit?: Unit } | { value: string; unit?: undefined });

/** A value that is only shown, under its name. A number reads in its `unit`, as it would on a knob. */
export const Readout = ({ label, note, size = "md", value, unit = "plain" }: ReadoutProps) => (
  <div data-part="readout" data-size={size}>
    <span data-part="caption">{label}</span>
    <span data-part="value">{typeof value === "number" ? read(unit, value) : value}</span>
    {note && <span data-part="note">{note}</span>}
  </div>
);
