import { AlertDialog, AlertDialogBackdrop, AlertDialogClose, AlertDialogContent, AlertDialogDescription, AlertDialogTitle, createConfirm } from "@ui-sdk/react/alert-dialog";
import { Dialog as Behavior, DialogBackdrop, DialogClose, DialogContent, DialogDescription, DialogTitle, DialogTrigger } from "@ui-sdk/react/dialog";
import type { ComponentProps, ReactElement, ReactNode } from "react";
import type { ButtonVariant } from "../core";
import { Button, IconButton } from "./button";

/** A button at the foot of a dialog. It closes the dialog once `onSelect` is done; while a promise from it runs the dialog waits, and it stays open if that fails. */
export type DialogAction = { label: string; variant?: ButtonVariant; onSelect?: () => unknown };

export type DialogProps = Pick<ComponentProps<typeof Behavior>, "open" | "defaultOpen" | "onOpenChange"> & {
  trigger?: ReactElement;
  title: string;
  description?: string;
  actions?: readonly DialogAction[];
  children?: ReactNode;
};

export const Dialog = ({ trigger, title, description, actions, children, ...rest }: DialogProps) => (
  <Behavior {...rest}>
    {trigger && <DialogTrigger render={trigger} />}
    <DialogBackdrop />
    <DialogContent>
      <div data-part="dialog-words">
        <DialogTitle>{title}</DialogTitle>
        {description && <DialogDescription>{description}</DialogDescription>}
      </div>
      {children && <div data-part="dialog-body">{children}</div>}
      {actions && (
        <div data-part="dialog-actions">
          {actions.map((action) => (
            <DialogClose key={action.label} action={action.onSelect} render={<Button variant={action.variant}>{action.label}</Button>} />
          ))}
        </div>
      )}
      <span data-part="dialog-close">
        <DialogClose render={<IconButton size="sm" variant="ghost" icon="close" label="Close" />} />
      </span>
    </DialogContent>
  </Behavior>
);

export type Question = { title: string; description?: string; confirm: string; cancel?: string; danger?: boolean };

const ask = createConfirm<Question>();

/** Asks a question that must be answered, from anywhere: `if (await confirm({ title: "Delete this track?", confirm: "Delete" }))`. `Overlays` shows it. */
export const confirm = (question: Question) => ask(question);

export const Confirm = () => (
  <AlertDialog controller={ask.controller}>
    <AlertDialogBackdrop />
    <AlertDialogContent<Question>>
      {({ payload }) =>
        payload && (
          <>
            <div data-part="dialog-words">
              <AlertDialogTitle>{payload.title}</AlertDialogTitle>
              {payload.description && <AlertDialogDescription>{payload.description}</AlertDialogDescription>}
            </div>
            <div data-part="dialog-actions">
              <AlertDialogClose render={<Button>{payload.cancel ?? "Cancel"}</Button>} />
              <AlertDialogClose value="confirm" render={<Button variant={payload.danger ? "danger" : "primary"}>{payload.confirm}</Button>} />
            </div>
          </>
        )
      }
    </AlertDialogContent>
  </AlertDialog>
);
