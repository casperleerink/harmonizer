import { createToaster, Toast, ToastAction, ToastDescription, ToastRegion, ToastTitle } from "@ui-sdk/react/toast";
import { toast as rules, type ToastTone } from "../core";
import { Button } from "./button";
import { Confirm } from "./dialog";

const toaster = createToaster({ duration: rules.duration });

export type ToastOptions = {
  description?: string;
  tone?: ToastTone;
  action?: { label: string; onSelect: () => unknown };
  duration?: number;
};

/** Says what just happened, from anywhere: `toast("Saved")`. `Overlays` shows it. */
export const toast = (title: string, { description, tone, action, duration }: ToastOptions = {}) =>
  toaster(title, { description, type: tone, duration, action: action && { label: action.label, onAction: action.onSelect } });

/** Where toasts and questions show. An app has one, at its root. */
export const Overlays = () => (
  <>
    <ToastRegion toaster={toaster} maxVisible={rules.visible}>
      {(item) => (
        <Toast>
          {item.type in rules.tones && <span data-part="toast-dot" />}
          <div data-part="toast-words">
            <ToastTitle />
            <ToastDescription />
          </div>
          {item.action && <ToastAction render={<Button size="sm">{String(item.action.label)}</Button>} />}
        </Toast>
      )}
    </ToastRegion>
    <Confirm />
  </>
);
