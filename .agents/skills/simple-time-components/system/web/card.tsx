import type { ReactNode } from "react";
import { panel } from "../core";
import { Bar } from "./bar";

export type CardProps = {
  title?: string;
  description?: string;
  /** What acts on the whole card: a button, a toggle, a menu, a toolbar. It stands at the end of the head, small and quiet. */
  action?: ReactNode;
  /** The buttons that answer the card, the main one last. */
  footer?: ReactNode;
  children: ReactNode;
};

export const Card = ({ title, description, action, footer, children }: CardProps) => (
  <section data-part="card">
    {(title || action) && (
      <header data-part="card-head">
        <div data-part="card-words">
          {title && <h3 data-part="card-title">{title}</h3>}
          {description && <p data-part="card-description">{description}</p>}
        </div>
        {action && (
          <div data-part="card-action">
            <Bar size={panel.card.head} toolbar={false}>
              {action}
            </Bar>
          </div>
        )}
      </header>
    )}
    <div data-part="card-body">
      {children}
      {footer && <footer data-part="card-actions">{footer}</footer>}
    </div>
  </section>
);

export type GroupProps = { title: string; children: ReactNode };

/** A part of what a card holds, under a name of its own. */
export const Group = ({ title, children }: GroupProps) => (
  <section data-part="group">
    <h4 data-part="group-title">{title}</h4>
    <div data-part="group-body">{children}</div>
  </section>
);
