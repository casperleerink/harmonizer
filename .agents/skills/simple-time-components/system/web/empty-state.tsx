import type { ReactNode } from "react";
import type { IconName } from "../core";
import { Icon } from "./icon";

export type EmptyStateProps = {
  icon?: IconName;
  /** What is missing. */
  title: string;
  /** Why, or what to do about it. */
  description?: string;
  /** The one button that does something about it. */
  action?: ReactNode;
};

/** What a place says when it holds nothing. It stands in the middle of the room it is given. */
export const EmptyState = ({ icon, title, description, action }: EmptyStateProps) => (
  <div data-part="empty">
    {icon && <Icon name={icon} />}
    <div data-part="empty-words">
      <p data-part="empty-title">{title}</p>
      {description && <p data-part="empty-description">{description}</p>}
    </div>
    {action}
  </div>
);
