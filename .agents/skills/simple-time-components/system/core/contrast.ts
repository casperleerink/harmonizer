type Rgba = [r: number, g: number, b: number, a: number];

const parse = (hex: string): Rgba => {
  const n = (i: number) => Number.parseInt(hex.slice(i, i + 2), 16);
  return [n(1), n(3), n(5), hex.length === 9 ? n(7) / 255 : 1];
};

/** `top` laid over the opaque `bottom`, at `alpha` of its own. */
export const over = (top: string, bottom: string, alpha = 1): string => {
  const [t, b] = [parse(top), parse(bottom)];
  const a = t[3] * alpha;
  const mix = (i: 0 | 1 | 2) =>
    Math.round(t[i] * a + b[i] * (1 - a))
      .toString(16)
      .padStart(2, "0");
  return `#${mix(0)}${mix(1)}${mix(2)}`;
};

export const luminance = (hex: string) => {
  const channel = (v: number) => (v / 255 <= 0.03928 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4);
  const [r, g, b] = parse(hex);
  return 0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b);
};

/** The WCAG contrast ratio of two opaque colours. */
export const contrast = (a: string, b: string) => {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
};
