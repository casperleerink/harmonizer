export const color = {
  frame: "#121317",
  surface: "#1B1D23",
  well: "#0E0F12",
  raised: "#2A2D35",
  ink: "#F4F5F7",
  onInk: "#121317",
  text: "#E9EBEF",
  textSecondary: "#989CA8",
  textMuted: "#838793",
  border: "#FFFFFF17",
  sound: "#7EE0A0",
  hot: "#F3D27A",
  danger: "#F7657A",
} as const;

/** `capHeight` and `bearing` are shares of the font size: how tall a capital is, and the blank space before one. */
export const font = { family: "Instrument Sans", fallback: "system-ui, sans-serif", capHeight: 0.72, bearing: 0.08 } as const;

/** The sizes text comes in: its size and the height of its line in points, and how far its letters are pulled together, as a share of the size. */
export const text = {
  xs: { size: 12, line: 16, tracking: 0 },
  sm: { size: 14, line: 20, tracking: 0 },
  base: { size: 16, line: 24, tracking: 0 },
  lg: { size: 18, line: 28, tracking: 0 },
  xl: { size: 20, line: 28, tracking: 0 },
  "2xl": { size: 24, line: 32, tracking: 0 },
  "3xl": { size: 30, line: 36, tracking: -0.02 },
  "4xl": { size: 36, line: 40, tracking: -0.02 },
  "5xl": { size: 48, line: 52, tracking: -0.03 },
  "6xl": { size: 60, line: 64, tracking: -0.03 },
} as const satisfies Record<string, { size: number; line: number; tracking: number }>;

export const weight = { regular: 400, medium: 500, semibold: 600 } as const;

/** Every distance the system allows, in points. */
export const space = [0, 2, 4, 6, 8, 10, 12, 14, 16, 24, 32] as const;

export const radius = { sm: 6, md: 10, lg: 14, full: 999 } as const;

/** What text and controls sit on. */
export const grounds = ["frame", "surface"] as const satisfies readonly Color[];

/**
 * Keyboard focus on any control: a line on its edge and a soft ring around it, in the control's own colour.
 * The line is as faint as it can be and still reach `contrast` against every ground. Sizes in points.
 */
export const focus = { line: 1, ring: 3, gap: 2, contrast: 3.5, ringAlpha: 0.05 } as const;

/** The line around a control, as a share of the strength it has under keyboard focus. */
export const edge = { rest: 0.3, hover: 0.5 } as const;

/** How much of its own text colour a control lays over its fill, and how far it fades when disabled. */
export const state = { hover: 0.08, pressed: 0.14, disabled: 0.4 } as const;

/**
 * How things move. What comes or goes starts fast and settles, on the `out` curve. What goes from one place to another on the page starts and ends gently, on the `inOut` curve.
 * Only what is cheap to draw moves: how see-through a thing is, where it is, how big it is drawn and how much of it shows. Two things change their real size: a part that folds open, at the height it takes, and a toast that takes the height of the one in front of it.
 * A press gives way at once. A float goes faster than it came, and grows out of what opened it, from `scale`.
 * A dialog grows out of its own middle and takes a little longer. A toast slides in from the edge it sits on, slower and softer.
 * While the keyboard was used last nothing moves at all, but a toast, which is news and not an answer. With reduced motion things fade but stay in place.
 * What runs for as long as a task takes, like a spinner, runs at one speed.
 * `finger` is the least size a control has to a finger, however small it is drawn. Times in milliseconds.
 */
export const motion = {
  out: [0.23, 1, 0.32, 1],
  inOut: [0.77, 0, 0.175, 1],
  press: { ms: 140, scale: 0.97 },
  float: { enter: 150, exit: 100, scale: 0.96 },
  dialog: { enter: 200, exit: 150, scale: 0.96 },
  toast: 400,
  slide: 150,
  finger: 44,
} as const;

export type Color = keyof typeof color;
export type Ground = (typeof grounds)[number];
export type Text = keyof typeof text;
export type Weight = keyof typeof weight;
export type Space = (typeof space)[number];
export type Radius = keyof typeof radius;
