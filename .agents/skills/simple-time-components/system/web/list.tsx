import { Listbox, ListboxItem, ListboxItemIcon } from "@ui-sdk/react/listbox";
import type { Alike } from "../core";
import { Icon } from "./icon";

export type ListRow<Value extends string> = { value: Value; label: string; description?: string; meta?: string; disabled?: boolean };

type Chosen<Value extends string> = {
  value?: NoInfer<Value> | null;
  defaultValue?: NoInfer<Value> | null;
  onValueChange?: (value: Value) => void;
  /** Enter or a double press on a row: to open what was chosen. */
  onOpen?: (value: Value) => void;
  onPress?: undefined;
};

type Pressed<Value extends string> = { onPress: (value: Value) => void } & Partial<Record<Exclude<keyof Chosen<Value>, "onPress">, undefined>>;

/** One row of a list is chosen, like a preset. With `onPress` nothing is chosen, and each row is pressed to do something, like opening a project. */
export type ListProps<Value extends string> = { label: string; rows: Alike<ListRow<Value>> } & (Chosen<Value> | Pressed<Value>);

const Held = ({ label, description, meta }: ListRow<string>) => (
  <>
    <span data-part="row-words">
      <span data-part="row-label">{label}</span>
      {description && <span data-part="row-description">{description}</span>}
    </span>
    {meta && <span data-part="row-meta">{meta}</span>}
  </>
);

export const List = <Value extends string>({ label, rows, onPress, onValueChange, onOpen, ...chosen }: ListProps<Value>) =>
  onPress ? (
    <ul data-part="list" aria-label={label}>
      {rows.map((row) => (
        <li key={row.value}>
          <button type="button" data-part="list-row" disabled={row.disabled} onClick={() => onPress(row.value)}>
            {row.icon && <Icon name={row.icon} />}
            <Held {...row} />
          </button>
        </li>
      ))}
    </ul>
  ) : (
    <Listbox<Value> aria-label={label} onValueChange={(value) => value !== null && onValueChange?.(value)} {...chosen}>
      {rows.map((row) => (
        <ListboxItem
          key={row.value}
          value={row.value}
          label={row.label}
          disabled={row.disabled}
          onFocus={(event) => event.currentTarget.scrollIntoView({ block: "nearest" })}
          onDoubleClick={() => onOpen?.(row.value)}
          onKeyDown={(event) => event.key === "Enter" && onOpen?.(row.value)}
        >
          {row.icon && (
            <ListboxItemIcon>
              <Icon name={row.icon} />
            </ListboxItemIcon>
          )}
          <Held {...row} />
        </ListboxItem>
      ))}
    </Listbox>
  );
