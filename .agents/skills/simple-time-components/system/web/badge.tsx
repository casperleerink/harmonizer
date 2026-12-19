import type { BadgeTone } from "../core";

export type BadgeProps = {
  /** How things stand: a dot in the colour of the tone goes before the word. */
  tone?: BadgeTone;
  children: string | number;
};

/** A word or a count on a thing. It only says something: what can be pressed is a button. */
export const Badge = ({ tone, children }: BadgeProps) => (
  <span data-part="badge" data-tone={tone}>
    {tone && <span data-part="badge-dot" />}
    <span data-part="label">{children}</span>
  </span>
);
