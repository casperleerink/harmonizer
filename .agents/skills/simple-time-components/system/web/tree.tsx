import { Tree as Behavior, TreeGroup, TreeItem, TreeItemIndicator, TreeItemLabel } from "@ui-sdk/react/tree";
import { Icon } from "./icon";

export type TreeNode<Value extends string> = { value: Value; label: string; meta?: string; disabled?: boolean; children?: readonly TreeNode<Value>[] };

export type TreeProps<Value extends string> = {
  label: string;
  nodes: readonly TreeNode<Value>[];
  value?: NoInfer<Value> | null;
  defaultValue?: NoInfer<Value> | null;
  onValueChange?: (value: Value) => void;
  /** The rows that are open. */
  expanded?: readonly NoInfer<Value>[];
  defaultExpanded?: readonly NoInfer<Value>[];
  onExpandedChange?: (expanded: Value[]) => void;
  /** Enter or a double press on a row that holds no rows: to open what was chosen. */
  onOpen?: (value: Value) => void;
};

/** One row is chosen, as in a list. A row that holds rows opens and closes when it is pressed. */
export const Tree = <Value extends string>({ label, nodes, value, defaultValue, onValueChange, expanded, defaultExpanded, onExpandedChange, onOpen }: TreeProps<Value>) => {
  const rows = (held: readonly TreeNode<Value>[]) =>
    held.map((node) => {
      const open = node.children ? undefined : () => onOpen?.(node.value);
      return (
        <TreeItem
          key={node.value}
          value={node.value}
          label={node.label}
          disabled={node.disabled}
          onFocus={(event) => event.target === event.currentTarget && event.currentTarget.firstElementChild?.scrollIntoView({ block: "nearest" })}
          onKeyDown={(event) => event.target === event.currentTarget && event.key === "Enter" && open?.()}
        >
          <TreeItemLabel onDoubleClick={open}>
            <TreeItemIndicator>{node.children && <Icon name="right" />}</TreeItemIndicator>
            <span data-part="row-words">
              <span data-part="row-label">{node.label}</span>
            </span>
            {node.meta && <span data-part="row-meta">{node.meta}</span>}
          </TreeItemLabel>
          {node.children && <TreeGroup>{rows(node.children)}</TreeGroup>}
        </TreeItem>
      );
    });
  return (
    <Behavior
      aria-label={label}
      activation="automatic"
      value={value}
      defaultValue={defaultValue}
      onValueChange={(next) => next !== null && onValueChange?.(next as Value)}
      expanded={expanded && [...expanded]}
      defaultExpanded={defaultExpanded && [...defaultExpanded]}
      onExpandedChange={(next) => onExpandedChange?.(next as Value[])}
    >
      {rows(nodes)}
    </Behavior>
  );
};
