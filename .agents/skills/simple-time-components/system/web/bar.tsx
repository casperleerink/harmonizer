import { createContext, type ReactNode, useContext } from "react";
import { type ControlSize, toolbar } from "../core";

type Bar = { size: ControlSize; variant: typeof toolbar.variant; toolbar: boolean };

const Within = createContext<Bar | null>(null);

/**
 * A bar is a toolbar or the head of a card. The controls in it take its size and its quiet look, unless they are given their own.
 * In a toolbar the arrow keys walk every control. Toggles and segmented controls join by themselves, a button has to be drawn as a toolbar's button.
 */
export const useBar = () => useContext(Within);

export const Bar = ({ size, toolbar: inToolbar, children }: { size: ControlSize; toolbar: boolean; children: ReactNode }) => (
  <Within value={{ size, variant: toolbar.variant, toolbar: inToolbar }}>{children}</Within>
);
