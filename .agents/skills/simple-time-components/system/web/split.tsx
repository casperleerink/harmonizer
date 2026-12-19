import { Resizable, ResizableHandle, ResizablePanel } from "@ui-sdk/react/resizable";
import { Fragment, type ReactNode } from "react";
import { type Orientation, type SplitSize, split } from "../core";

export type SplitPane = {
  /** What the part is. The handle after it is named by it: "Resize browser". */
  label: string;
  /** How big it starts. Parts without a size share what is left. */
  size?: SplitSize;
  min?: SplitSize;
  max?: SplitSize;
  /** It folds away when the handle is dragged past half of its least size, on Enter, and on a double press on the handle. */
  collapsible?: boolean;
  content: ReactNode;
};

export type SplitProps = {
  /** Side by side, or one over another. */
  orientation?: Orientation;
  panes: readonly SplitPane[];
  /** When a drag ends or a key is let go: the size of each part in percent, to save. */
  onLayoutCommit?: (layout: number[]) => void;
  /** A name to remember the sizes under, so they are the same on the next visit. */
  saveAs?: string;
};

/** Parts that share the room of what holds them, which has to have a size of its own. The gap between two parts is dragged to resize them. */
export const Split = ({ orientation = "horizontal", panes, onLayoutCommit, saveAs }: SplitProps) => (
  <Resizable orientation={orientation} step={split.step} largeStep={split.largeStep} autoSaveId={saveAs} onLayoutCommit={(layout) => onLayoutCommit?.(layout)}>
    {panes.map((pane, index) => {
      const before = panes[index - 1];
      return (
        <Fragment key={pane.label}>
          {before && <ResizableHandle aria-label={`Resize ${before.label}`} />}
          <ResizablePanel defaultSize={pane.size} minSize={pane.min} maxSize={pane.max} collapsible={pane.collapsible}>
            {pane.content}
          </ResizablePanel>
        </Fragment>
      );
    })}
  </Resizable>
);
