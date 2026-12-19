import { Tabs as Behavior, TabsIndicator, TabsList, TabsPanel, TabsTab } from "@ui-sdk/react/tabs";
import type { ComponentProps, ReactNode } from "react";
import type { Alike, TabsSize } from "../core";
import { Icon } from "./icon";

export type TabsProps<Value extends string> = Pick<ComponentProps<typeof Behavior>, "orientation"> & {
  label: string;
  tabs: Alike<{ value: Value; label: string; disabled?: boolean; content: ReactNode }>;
  value?: NoInfer<Value>;
  defaultValue?: NoInfer<Value>;
  onValueChange?: (value: Value) => void;
  size?: TabsSize;
};

export const Tabs = <Value extends string>({ label, tabs, size = "md", onValueChange, ...rest }: TabsProps<Value>) => (
  <Behavior<Value> onValueChange={(value) => value !== null && onValueChange?.(value)} {...rest}>
    <TabsList aria-label={label} data-size={size}>
      {tabs.map((tab) => (
        <TabsTab key={tab.value} value={tab.value} disabled={tab.disabled}>
          {tab.icon && <Icon name={tab.icon} />}
          <span data-part="label">{tab.label}</span>
        </TabsTab>
      ))}
      <TabsIndicator />
    </TabsList>
    {tabs.map((tab) => (
      <TabsPanel key={tab.value} value={tab.value}>
        {tab.content}
      </TabsPanel>
    ))}
  </Behavior>
);
