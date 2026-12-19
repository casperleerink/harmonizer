import {
  Command as Behavior,
  type CommandData,
  type CommandDataItem,
  CommandEmpty,
  CommandGroup,
  CommandGroupLabel,
  CommandInput,
  CommandItem,
  CommandItemIcon,
  CommandList,
  CommandShortcut,
} from "@ui-sdk/react/command";
import { Dialog, DialogBackdrop, DialogContent, DialogTitle, DialogTrigger } from "@ui-sdk/react/dialog";
import { useShortcut } from "@ui-sdk/react/shortcuts";
import { type ReactElement, type ReactNode, useState } from "react";
import { command, type IconName } from "../core";
import { Icon } from "./icon";

/** One thing the app can do. The palette closes once `onSelect` is done; while a promise from it runs the palette waits, and it stays open if that fails. */
export type Command = { label: string; icon?: IconName; shortcut?: string; keywords?: readonly string[]; disabled?: boolean; onSelect: () => unknown };

export type CommandEntry = Command | { type: "group"; label: string; items: readonly Command[] };

export type CommandPaletteProps = {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** What the palette searches, as its field says it: "Search commands". */
  label: string;
  commands: readonly CommandEntry[];
  trigger?: ReactElement;
  shortcut?: string;
  /** What the list says when nothing in it matches what was typed. */
  empty?: string;
};

type Found = Map<string, Command>;

const listed = (commands: readonly Command[], path: string, found: Found): CommandDataItem[] =>
  commands.map((entry, index) => {
    const value = `${path}${index}`;
    found.set(value, entry);
    return { value, label: entry.label, keywords: entry.keywords && [...entry.keywords], disabled: entry.disabled, shortcut: entry.shortcut };
  });

const rows = (items: CommandData, found: Found): ReactNode =>
  items.map((entry) => {
    if (typeof entry !== "string" && "type" in entry)
      return (
        entry.type === "group" && (
          <CommandGroup key={entry.label}>
            <CommandGroupLabel data-inset="">{entry.label}</CommandGroupLabel>
            {rows(entry.items, found)}
          </CommandGroup>
        )
      );
    const value = typeof entry === "string" ? entry : entry.value;
    const row = found.get(value);
    return (
      row && (
        <CommandItem key={value} value={value} label={row.label} disabled={row.disabled} shortcut={row.shortcut} data-inset={row.icon ? undefined : ""}>
          {row.icon && (
            <CommandItemIcon>
              <Icon name={row.icon} />
            </CommandItemIcon>
          )}
          <span data-part="label">{row.label}</span>
          {row.shortcut && <CommandShortcut />}
        </CommandItem>
      )
    );
  });

/**
 * Every command of the app in one list that is searched by typing. It opens with its shortcut from anywhere, and with `trigger` if it has one.
 * The names of its rows stand under what is typed, so a row without an icon leaves the room of one.
 */
export const CommandPalette = ({ label, commands, trigger, shortcut = command.shortcut, empty = "No results", open, defaultOpen = false, onOpenChange }: CommandPaletteProps) => {
  const [own, setOwn] = useState(defaultOpen);
  const shown = open ?? own;
  const show = (next: boolean) => {
    setOwn(next);
    onOpenChange?.(next);
  };
  useShortcut(shortcut, () => show(true));
  const found: Found = new Map();
  const items = commands.flatMap<CommandData[number]>((entry, index) =>
    "type" in entry ? [{ type: "group" as const, label: entry.label, items: listed(entry.items, `${index}.`, found) }] : listed([entry], `${index}.`, found),
  );
  return (
    <Dialog open={shown} onOpenChange={show}>
      {trigger && <DialogTrigger render={trigger} />}
      <DialogBackdrop />
      <DialogContent data-part="palette">
        <DialogTitle>{label}</DialogTitle>
        <Behavior
          items={items}
          onAction={async (value) => {
            await found.get(value)?.onSelect();
            show(false);
          }}
        >
          <div data-part="palette-field">
            <Icon name="search" />
            <CommandInput aria-label={label} placeholder={`${label}…`} />
          </div>
          <CommandEmpty>{empty}</CommandEmpty>
          <CommandList data-size={command.rows}>{(state) => rows(state.items, found)}</CommandList>
        </Behavior>
      </DialogContent>
    </Dialog>
  );
};
