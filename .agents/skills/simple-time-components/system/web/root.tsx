import { type ReactNode, useEffect } from "react";
import { systemCss } from "./css";
import { Overlays } from "./toast";

/** Tells the stylesheet whether the keyboard or the pointer was used last, so that nothing moves after a key. */
const useInput = () =>
  useEffect(() => {
    const root = document.documentElement;
    const by = (input: "keyboard" | "pointer") => () => {
      if (root.dataset.input !== input) root.dataset.input = input;
    };
    const used = { keydown: by("keyboard"), pointerdown: by("pointer"), pointermove: by("pointer") };
    for (const [event, note] of Object.entries(used)) document.addEventListener(event, note, { capture: true, passive: true });
    return () => {
      for (const [event, note] of Object.entries(used)) document.removeEventListener(event, note, { capture: true });
    };
  }, []);

/** The root of an app, once: it brings the styles of the system, and shows the toasts and questions that are asked from anywhere. */
export const System = ({ children }: { children: ReactNode }) => {
  useInput();
  return (
    <>
      {/* biome-ignore lint/security/noDangerouslySetInnerHtml: a stylesheet must not be escaped, and this one is made by the system itself */}
      <style dangerouslySetInnerHTML={{ __html: systemCss }} />
      {children}
      <Overlays />
    </>
  );
};
