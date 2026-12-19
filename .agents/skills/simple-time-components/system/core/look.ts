import { contrast, luminance, over } from "./contrast";
import type { Look } from "./control";
import { type Color, color, edge, focus, grounds } from "./tokens";

const hundredths = (value: number) => Math.round(value * 100) / 100;

/** The faintest a line in `tone` can be and still reach `focus.contrast` on every ground. */
const visible = (tone: Color) => {
  for (let alpha = 0.05; alpha < 1; alpha += 0.05) if (grounds.every((ground) => contrast(over(color[tone], color[ground], alpha), color[ground]) >= focus.contrast)) return hundredths(alpha);
  return 1;
};

/** How strong the line around a control is drawn: at rest, under the pointer and under keyboard focus. */
export const edgeOf = (tone: Color) => {
  const focused = visible(tone);
  return { rest: hundredths(focused * edge.rest), hover: hundredths(focused * edge.hover), focus: focused };
};

/** Keyboard focus: a line on the control's edge and a soft ring around it, in the control's own colour. The line stands off a bright fill. */
export const focusOf = (look: Look) => {
  const bright = look.fill !== undefined && luminance(over(color[look.fill], color.frame)) > 0.5 ? look.fill : undefined;
  const tone = bright ?? look.edge ?? look.text;
  return { color: tone, lineAlpha: visible(tone), ringAlpha: focus.ringAlpha, gap: bright ? focus.gap : 0 };
};
