import {
  actions,
  type BadgeTone,
  type Box,
  badge,
  boxed,
  button,
  type Color,
  type ControlSize,
  choice,
  clearance,
  collapsible,
  color,
  command,
  control,
  dialog,
  edgeOf,
  empty,
  fader,
  field,
  focus,
  focusOf,
  font,
  type Gap,
  gaps,
  icons,
  knob,
  type Look,
  lengths,
  list,
  type MenuSize,
  type MeterKind,
  menu,
  menubar,
  meter,
  motion,
  nested,
  type Orientation,
  panel,
  popover,
  progress,
  type ReadoutSize,
  radius,
  readout,
  type ScrollSize,
  type SpinnerSize,
  scroll,
  segmented,
  select,
  space,
  split,
  state,
  type Text,
  tabBox,
  tabs,
  text,
  toast,
  toggle,
  toolbar,
  tooltip,
  tree,
  type ValueSize,
  valueControl,
  type Weight,
  type Words,
  type Writing,
  weight,
  within,
  writing,
} from "../core";

const kebab = (name: string) => name.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`);
const ref = (group: string, name: string | number) => `var(--${group}-${kebab(String(name))})`;
const declare = (group: string, values: Record<string, string | number>, unit = "") =>
  Object.entries(values)
    .map(([name, value]) => `--${group}-${kebab(name)}:${value}${unit};`)
    .join("");
const at = (tone: string, alpha: number) => `color-mix(in srgb,${tone} ${Math.round(alpha * 1000) / 10}%,transparent)`;
const sizes = Object.keys(control.sizes) as ControlSize[];
const px = (points: number) => `${points}px`;

const tokens = `:root{${declare("color", color)}${space.map((points) => `--space-${points}:${points}px;`).join("")}${declare("radius", radius, "px")}--font:"${font.family}",${font.fallback}}`;

const icon = `[data-part="icon"]{display:block;flex:none;width:${control.sizes.md.icon}px;height:${control.sizes.md.icon}px;fill:none;stroke:currentColor;stroke-width:${icons.stroke};stroke-linecap:round;stroke-linejoin:round}`;

const type = (name: Text, w: Weight) =>
  `font-family:var(--font);font-size:${text[name].size}px;line-height:${text[name].line}px;letter-spacing:${text[name].tracking}em;font-weight:${weight[w]};font-variant-numeric:tabular-nums;-webkit-font-smoothing:antialiased`;

/** The box of a control: its height, the distance from its edge to an icon, and the padding text carries itself. */
const sized = (at: string, s: Box, w: Weight) => [
  `${at}{height:${s.height}px;padding:0 ${s.padX}px;gap:${s.gap}px;${type(s.text, w)}}`,
  `${at} [data-part="label"]{padding:0 ${s.labelPad}px}`,
  `${at} [data-part="icon"]{width:${s.icon}px;height:${s.icon}px}`,
];

const written = ({ text: size, weight: w, color: tone }: Words) => `${type(size, w)};color:${ref("color", tone)}`;

/** How far a name at the top of a panel is moved up, so that the padding is measured to its capitals and not to the line of `height` they stand in the middle of. */
const capped = (words: Words, height: number = text[words.text].line) => (font.capHeight * text[words.text].size - height) / 2;

/** Only a pointer that can rest on a thing hovers. A finger would leave the hover behind after a tap. */
const hovered = (rule: string) => `@media (hover:hover) and (pointer:fine){${rule}}`;
const ease = `cubic-bezier(${motion.out.join(",")})`;
const glide = `cubic-bezier(${motion.inOut.join(",")})`;

/** While the keyboard was used last, nothing moves. A toast still does: it is news, and not the answer to a key. */
const keyed = `:root[data-input="keyboard"] :not([data-slot="toast"])`;
const unmoved = `${keyed},${keyed}::before,${keyed}::after{transition:none}`;

const filled = (control: string, look: Look) => `${control}{background-color:${look.fill ? ref("color", look.fill) : "transparent"};color:${ref("color", look.text)}}`;

const line = (tone: Color, alpha: number) => `inset 0 0 0 ${focus.line}px ${at(ref("color", tone), alpha)}`;

/**
 * The line around a control, and its keyboard focus: the line on its edge and the ring around it.
 * Each state weighs the same, so the later one wins: rest, then the pointer, then focus.
 */
const outlined = (control: string, look: Look, when: { hover?: string; focus?: string }) => {
  const { color: tone, lineAlpha, ringAlpha, gap } = focusOf(look);
  const ring = `0 0 0 ${gap + focus.line + focus.ring}px ${at(ref("color", tone), ringAlpha)}`;
  const edge = look.edge && { tone: look.edge, ...edgeOf(look.edge) };
  return [
    ...(edge ? [`${control}{box-shadow:${line(edge.tone, edge.rest)}}`] : []),
    ...(edge && when.hover ? [hovered(`${control}:where(${when.hover}){box-shadow:${line(edge.tone, edge.hover)}}`)] : []),
    ...(when.focus
      ? [
          edge
            ? `${control}:where(${when.focus}){box-shadow:${line(tone, lineAlpha)},${ring}}`
            : `${control}:where(${when.focus}){outline:${focus.line}px solid ${at(ref("color", tone), lineAlpha)};outline-offset:${gap}px;box-shadow:${ring}}`,
        ]
      : []),
  ];
};

/** A control lays some of its own text colour over its fill while the pointer is on it, and more while it is held. */
const layered = (control: string) => `${control}{background-image:linear-gradient(var(--state,transparent),var(--state,transparent))}`;
const layer = (control: string, amount: number) => `${control}{--state:${at("currentColor", amount)}}`;

/**
 * A control that is pressed: it gives way a little while held. While what it opened is open, it looks as it does under the pointer.
 * To a finger it is never smaller than `motion.finger`.
 */
const pressable = (control: string, live: string, corner: string) => [
  `${control}{box-sizing:border-box;position:relative;display:inline-flex;flex:none;align-items:center;justify-content:center;margin:0;border:0;border-radius:${corner};white-space:nowrap;text-decoration:none;cursor:default;user-select:none;touch-action:manipulation;-webkit-tap-highlight-color:transparent;transition:scale ${motion.press.ms}ms ${ease}}`,
  layered(control),
  hovered(layer(`${control}:hover${live}`, state.hover)),
  layer(`${control}[data-open]${live}`, state.hover),
  layer(`${control}:active${live}`, state.pressed),
  `${control}:active${live}{scale:${motion.press.scale}}`,
  `@media (pointer:coarse){${control}::before{content:"";position:absolute;inset:min(0px,(100% - ${motion.finger}px)/2)}}`,
];

const B = `:is([data-slot="button"],[data-slot="toggle"],[data-slot="toolbar-button"])[data-variant]`;
const pressedToggle = `[data-slot="toggle"][data-variant][data-pressed]`;

const buttons = [
  ...pressable(B, `:not([data-disabled],[data-pending])`, ref("radius", button.radius)),
  `${B}:is([data-disabled],[data-pending]){opacity:${state.disabled}}`,
  ...sizes.flatMap((size) => [...sized(`${B}[data-size="${size}"]`, nested(size, 0), button.weight), `${B}[data-size="${size}"][data-icon-only]{width:${control.sizes[size].height}px;padding:0}`]),
  ...Object.entries(button.variants).flatMap(([name, look]) => {
    const variant = `${B}[data-variant="${name}"]`;
    return [filled(variant, look), ...outlined(variant, look, { focus: ":focus-visible" })];
  }),
  filled(pressedToggle, toggle.pressed),
  ...outlined(pressedToggle, toggle.pressed, { focus: ":focus-visible" }),
];

const F = `[data-slot="field"]`;
/** The box text is typed in: that of a text field, of a combobox and of a number field. */
const NG = `[data-slot="number-input-group"]`;
const G = `:is([data-slot="input-group"],[data-part="combobox-box"],${NG})`;
const PF = `[data-part="palette-field"]`;
/** Where text is typed: the box of a field, and the field of a command palette. */
const typed = `:is(${G},${PF})`;
const words = (part: string, line: Words) => `${F} [data-slot="field-${part}"]{margin:0;${written(line)}}`;
const invalid = `${F}[data-invalid] ${G}`;
const TA = `[data-slot="textarea"]`;
const area = boxed(field.area.size);
/** The room above and below the lines of a text area: what one line has in the box of a text field. */
const areaPad = (area.height - text[area.text].line) / 2;
const lines = (count: number | string) => `calc(${count}*${px(text[area.text].line)} + ${px(2 * areaPad)})`;
const typedIn = (group: string, look: Look) => [filled(group, look), ...outlined(group, look, { hover: ":hover:not([data-disabled])", focus: ":has(input:focus-visible)" })];

const fields = [
  `${F}{position:relative;display:flex;flex-direction:column;gap:${field.gap}px}`,
  `${F}[data-disabled]{opacity:${state.disabled}}`,
  words("label", field.label),
  words("description", field.description),
  words("error", field.error),
  `${G}{box-sizing:border-box;display:flex;align-items:center;border-radius:${ref("radius", field.input.radius)};cursor:text}`,
  `${typed} input{flex:1;min-width:0;height:100%;margin:0;border:0;outline:0;background:none;color:inherit;font:inherit}`,
  `${typed} [data-part="icon"]{color:${ref("color", field.input.icon)}}`,
  `${typed} input::placeholder{color:${ref("color", field.input.placeholder)};opacity:1}`,
  ...field.input.sizes.flatMap((size) => sized(`${G}[data-size="${size}"]`, boxed(size), field.input.weight)),
  ...typedIn(G, field.input.looks.valid),
  ...typedIn(invalid, field.input.looks.invalid),
  `${TA}{box-sizing:border-box;display:block;width:100%;min-height:${lines(`var(--rows,${field.area.rows})`)};max-height:${lines(field.area.most)};margin:0;padding:${px(areaPad)} ${px(area.padX + area.labelPad)};border:0;outline:0;border-radius:${ref("radius", field.input.radius)};resize:none;${type(area.text, field.input.weight)}}`,
  `${TA}::placeholder{color:${ref("color", field.input.placeholder)};opacity:1}`,
  filled(TA, field.input.looks.valid),
  ...outlined(TA, field.input.looks.valid, { hover: ":hover:not([data-disabled])", focus: ":focus-visible" }),
  ...outlined(`${F}[data-invalid] ${TA}`, field.input.looks.invalid, { hover: ":hover:not([data-disabled])", focus: ":focus-visible" }),
];

const steppers = (group: string) => `${group} :is([data-slot="number-input-decrement"],[data-slot="number-input-increment"])`;
const stepper = steppers(NG);
const scrub = `[data-slot="number-input-scrub-area"]`;

/** The buttons of a number field are boxes `inset` inside its box, so the room around their icons is the room an icon has in the box. */
const numbers = [
  `${F} [data-slot="number-input"]{display:flex;flex-direction:column}`,
  `${scrub}{display:flex;align-self:flex-start;cursor:ew-resize;touch-action:none;user-select:none}`,
  `${scrub}:is([data-disabled],[data-readonly]){cursor:default}`,
  `${NG} [data-part="suffix"]{flex:none;color:${ref("color", field.number.suffix)}}`,
  ...pressable(stepper, `:not([data-disabled])`, px(radius[field.input.radius] - field.number.inset)),
  `${stepper}{padding:0;outline:0;font:inherit}`,
  filled(stepper, field.number.step),
  `${stepper}[data-disabled]{opacity:${state.disabled}}`,
  ...field.input.sizes.flatMap((size) => {
    const box = boxed(size);
    const side = box.height - 2 * field.number.inset;
    return [
      `${NG}[data-size="${size}"]{padding-right:${px(field.number.inset)}}`,
      `${NG}[data-size="${size}"] [data-part="suffix"]{padding:0 ${px(box.labelPad)}}`,
      `${steppers(`${NG}[data-size="${size}"]`)}{width:${px(side)};height:${px(side)}}`,
    ];
  }),
];

const S = `[data-slot="segmented-control"]`;
const I = `[data-slot="segmented-control-item"]`;

const idle = `:not([data-disabled],[data-checked])`;

const segments = [
  `${S}{position:relative;display:inline-flex;flex:none;gap:${segmented.gap}px;padding:${segmented.inset}px;border-radius:${ref("radius", segmented.radius)}}`,
  `${S}[data-disabled]{opacity:${state.disabled}}`,
  filled(S, segmented.track),
  ...outlined(S, segmented.track, {}),
  ...pressable(I, idle, ref("radius", segmented.radius)),
  filled(I, { text: segmented.track.text }),
  `${I}:is(:hover,:active)${idle}{color:${ref("color", segmented.checked.text)}}`,
  filled(`${I}[data-checked]`, segmented.checked),
  ...outlined(I, segmented.checked, { focus: ":focus-visible" }),
  ...sizes.flatMap((size) => sized(`${S}[data-size="${size}"] ${I}`, nested(size, segmented.inset), segmented.weight)),
];

const C = `[data-slot="number-input"][data-control]`;
const H = `${C} [data-part="handle"]`;
const grip = `${H} [data-part="grip"]`;
const V = `${C} [data-part="value"]`;
const { look, track } = valueControl;
const over = (alpha: number) => `color-mix(in srgb,${ref("color", look.text)} ${alpha * 100}%,${ref("color", look.fill)})`;

/** The sides of a control that runs up, or to the right. */
const axes = {
  vertical: { long: "height", short: "width", start: "bottom", end: "top", cross: "left", shift: "-50% 0", to: "top", cursor: "ns-resize" },
  horizontal: { long: "width", short: "height", start: "left", end: "right", cross: "top", shift: "0 -50%", to: "right", cursor: "ew-resize" },
} as const satisfies Record<Orientation, Record<string, string>>;
const orientations = Object.keys(axes) as Orientation[];
const valueSizes = Object.keys(valueControl.sizes) as ValueSize[];

const valueControls = [
  `${C}{display:inline-flex;flex:none;flex-direction:column;align-items:center;gap:${valueControl.gap}px}`,
  `${C}[data-disabled]{opacity:${state.disabled}}`,
  `${H}{position:relative;display:block;flex:none;outline:0;touch-action:none;user-select:none}`,
  filled(grip, look),
  hovered(`${H}:hover:not([aria-disabled="true"]) [data-part="grip"]{background-color:${over(state.hover)}}`),
  `${H}[data-dragging] [data-part="grip"]{background-color:${over(state.pressed)}}`,
  ...outlined(grip, look, { focus: ":focus-visible *" }),
  `${C} [data-part="caption"]{max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;${written(valueControl.label)}}`,
  `${V}{position:relative;align-self:stretch;border-radius:${ref("radius", valueControl.value.radius)};text-align:center;white-space:nowrap;cursor:text;${written(valueControl.value)}}`,
  hovered(`${V}:hover{background-color:${at("currentColor", state.hover)}}`),
  `${V} input{position:absolute;inset:0;box-sizing:border-box;width:100%;margin:0;padding:0;border:0;outline:0;background:none;color:inherit;font:inherit;text-align:inherit;opacity:0}`,
  `${V}:has(input:focus-visible) input{opacity:1}`,
  `${V}:has(input:focus-visible) [data-part="readout"]{visibility:hidden}`,
  ...outlined(V, { text: valueControl.value.color }, { focus: ":has(input:focus-visible)" }),
];

const K = `${C}[data-control="knob"]`;
const stroke = (tone: Color, width: number) => `fill:none;stroke:${ref("color", tone)};stroke-width:${width};stroke-linecap:round`;

const knobs = [
  ...valueSizes.flatMap((size) => [
    `${K}[data-size="${size}"]{width:${valueControl.sizes[size].width}px}`,
    `${K}[data-size="${size}"] [data-part="handle"]{width:${knob.sizes[size]}px;height:${knob.sizes[size]}px}`,
  ]),
  `${K} [data-part="handle"]{border-radius:50%;cursor:${axes.vertical.cursor}}`,
  `${K} [data-part="dial"]{position:absolute;inset:0;display:block}`,
  `${K} [data-part="grip"]{position:absolute;inset:${((knob.grid / 2 - knob.grip) / knob.grid) * 100}%;border-radius:50%}`,
  `${K} [data-part="track"]{${stroke(track, knob.arc.stroke)}}`,
  `${K} [data-part="arc"]{${stroke(look.text, knob.arc.stroke)}}`,
  `${K} [data-part="pointer"]{${stroke(look.text, knob.pointer.stroke)}}`,
];

const FD = `${C}[data-control="fader"]`;
const travel = `(100% - ${fader.grip.length}px)`;

const faders = [
  `${FD} :is([data-part="rail"],[data-part="fill"],[data-part="grip"]){position:absolute;border-radius:${ref("radius", "full")}}`,
  `${FD} [data-part="rail"]{background-color:${ref("color", track)}}`,
  `${FD} [data-part="fill"]{background-color:${ref("color", look.text)}}`,
  `${FD} [data-part="grip"]::after{content:"";position:absolute;inset:0;margin:auto;border-radius:${px(fader.mark.stroke / 2)};background-color:currentColor}`,
  ...valueSizes.map((size) => `${FD}[data-orientation="vertical"][data-size="${size}"]{width:${valueControl.sizes[size].width}px}`),
  `${FD}[data-orientation="horizontal"]{display:grid;grid-template:"caption value" auto "handle handle" auto/1fr auto;align-items:center;justify-items:start;column-gap:${valueControl.gap * 2}px}`,
  `${FD}[data-orientation="horizontal"] [data-part="handle"]{grid-area:handle;justify-self:stretch;margin:0 ${px(-fader.grip.length / 2)}}`,
  `${FD}[data-orientation="horizontal"] [data-part="value"]{min-width:${valueControl.sizes.md.width / 2}px;margin-right:${px(-valueControl.gap)};padding:0 ${valueControl.gap}px;text-align:end}`,
  ...orientations.flatMap((orientation) => {
    const a = axes[orientation];
    const here = `${FD}[data-orientation="${orientation}"]`;
    const line = `${a.cross}:50%;${a.short}:${px(fader.rail)};translate:${a.shift}`;
    return [
      `${here} [data-part="handle"]{${a.short}:${px(fader.grip.width)};cursor:${a.cursor}}`,
      ...(orientation === "vertical" ? valueSizes.map((size) => `${here}[data-size="${size}"] [data-part="handle"]{${a.long}:${px(lengths[size] + fader.grip.length)}}`) : []),
      `${here} [data-part="rail"]{${line};${a.start}:${px(fader.grip.length / 2)};${a.end}:${px(fader.grip.length / 2)}}`,
      `${here} [data-part="fill"]{${line};${a.start}:calc(${px(fader.grip.length / 2)} + min(var(--origin),var(--position))*${travel});${a.long}:calc(max(var(--position) - var(--origin),var(--origin) - var(--position))*${travel})}`,
      `${here} [data-part="grip"]{${a.cross}:0;${a.short}:100%;${a.long}:${px(fader.grip.length)};${a.start}:calc(var(--position)*${travel})}`,
      `${here} [data-part="grip"]::after{${a.short}:${px(fader.mark.length)};${a.long}:${px(fader.mark.stroke)}}`,
    ];
  }),
];

const M = `[data-slot="meter"][data-size]`;
const bars = `[data-part="bars"]`;
const kinds = Object.keys(meter.kinds) as MeterKind[];
const zones = (kind: MeterKind) =>
  meter.kinds[kind].zones.map((zone, index, all) => `${ref("color", zone.color)} var(--zone-${index}) ${index + 1 < all.length ? `var(--zone-${index + 1})` : "100%"}`).join(",");

const meters = [
  `${bars}{display:flex;gap:${px(meter.gap)}}`,
  `${bars} [data-part="bar"]{position:relative;flex:none;overflow:hidden;border-radius:${ref("radius", "full")};background-color:${ref("color", meter.track)}}`,
  `${bars} :is([data-part="level"],[data-part="peak"]){position:absolute}`,
  `${bars} [data-part="level"]{inset:0}`,
  `${bars} [data-part="peak"]{background-color:${ref("color", look.text)}}`,
  `${M}[data-orientation="vertical"]{display:inline-flex;flex:none;margin:${px(fader.grip.length / 2)} 0}`,
  ...valueSizes.map((size) => `${M}[data-orientation="vertical"][data-size="${size}"]{height:${px(lengths[size])}}`),
  `${M}[data-orientation="horizontal"]{display:block}`,
  `${FD} ${bars}{position:absolute}`,
  ...orientations.flatMap((orientation) => {
    const a = axes[orientation];
    const here = `${bars}[data-orientation="${orientation}"]`;
    const [low, high] = ["calc(var(--from)*100%)", "calc((1 - var(--to))*100%)"];
    const clip = orientation === "vertical" ? `${high} 0 ${low} 0` : `0 ${high} 0 ${low}`;
    return [
      `${here}{flex-direction:${orientation === "vertical" ? "row" : "column"}}`,
      `${here} [data-part="bar"]{${a.short}:${px(meter.bar)};${a.long}:100%}`,
      `${here} [data-part="level"]{clip-path:inset(${clip})}`,
      ...kinds.map((kind) => `${here}[data-kind="${kind}"] [data-part="level"]{background-image:linear-gradient(to ${a.to},${zones(kind)})}`),
      `${here} [data-part="peak"]{${a.cross}:0;${a.short}:100%;${a.long}:${px(meter.peak)};${a.start}:calc(var(--peak)*(100% - ${px(meter.peak)}))}`,
      `${FD} ${here}{${a.cross}:50%;translate:${a.shift};${a.start}:${px(fader.grip.length / 2)};${a.end}:${px(fader.grip.length / 2)}}`,
    ];
  }),
];

const card = `[data-part="card"]`;

const body = `${card} [data-part="card-body"]`;
const head = control.sizes[panel.card.head].height;

/** The name of a card stands in the middle of the first line of its head, whether or not something is written under it. */
/** The head is moved into the padding, so that the capitals of the name stand `pad` from the top. What acts on the card moves to the side by its own padding, so that its last icon or word ends where what the card holds ends. */
const lift = px(capped(panel.card.title, head));

const cards = [
  `${card}{box-sizing:border-box;display:flex;flex-direction:column;gap:${px(panel.card.gap)};min-width:0;padding:${px(panel.card.pad)};border-radius:${ref("radius", panel.radius)};${type(writing.body.text, writing.body.weight)}}`,
  filled(card, panel.card.look),
  `${card} [data-part="card-head"]{display:flex;align-items:flex-start;justify-content:space-between;gap:${px(panel.card.gap)};min-height:${px(head)};margin-top:${lift}}`,
  `${card} [data-part="card-words"]{display:flex;flex-direction:column;min-width:0;padding-top:${px((head - text[panel.card.title.text].line) / 2)}}`,
  `${card} [data-part="card-title"]{margin:0;${written(panel.card.title)}}`,
  `${card} [data-part="card-description"]{margin:0;${written(panel.card.description)}}`,
  `${card} [data-part="card-action"]{display:flex;flex:none;align-items:center;gap:${px(toolbar.gap)};min-height:${px(head)};margin-right:${px(-control.sizes[panel.card.head].padX)}}`,
  `${card} [data-part="card-action"]:has([data-icon-only]:nth-last-child(1 of :not([data-slot="tooltip-content"]))){margin-right:${px(-boxed(panel.card.head).padX)}}`,
  `${body}{display:flex;flex:1 1 auto;flex-direction:column;gap:${px(gaps[panel.card.body])};min-width:0}`,
  `${card} [data-part="card-actions"]{display:flex;justify-content:flex-end;gap:${px(actions.gap)};margin-top:auto}`,
  `[data-part="group"]{display:flex;flex-direction:column;gap:${px(panel.card.group.gap)};min-width:0}`,
  `[data-part="group-title"]{margin:0;${written(panel.card.group.title)}}`,
  `[data-part="group-body"]{display:flex;flex-direction:column;gap:${px(gaps[panel.card.body])};min-width:0}`,
];

const set = `:is([data-part="stack"],[data-part="row"])`;
const ends = { start: "flex-start", center: "center", end: "flex-end", stretch: "stretch", between: "space-between" };

/** A divider lies across what holds it, so it stands upright in a row. */
const wide = `:is([data-slot="field"],[data-part="grow"],[data-slot="progress"],${FD}[data-orientation="horizontal"],${M}[data-orientation="horizontal"])`;

/** A divider lies across what holds it, so it stands upright in a row. In a row, what has no width of its own takes the room that is left, down to `field.minWidth`. */
const layouts = [
  `${set}{display:flex;min-width:0}`,
  `[data-part="stack"]{flex-direction:column}`,
  `[data-part="row"]{flex-wrap:wrap}`,
  `[data-part="row"]:not([data-equal])>${wide}{flex:1 1 ${px(field.minWidth)}}`,
  `[data-part="row"][data-equal]>:not([data-part="divider"]){flex:1 1 0;min-width:0}`,
  `[data-part="grow"]{display:grid;grid-template-columns:minmax(0,1fr);min-width:0}`,
  `[data-part="row"]>:is(${card},[data-part="grow"]:has(>${card})){align-self:stretch}`,
  ...(Object.keys(gaps) as Gap[]).map((gap) => `${set}[data-gap="${gap}"]{gap:${px(gaps[gap])}}`),
  ...(["start", "center", "end", "stretch"] as const).map((at) => `${set}[data-align="${at}"]{align-items:${ends[at]}}`),
  ...(["start", "center", "end", "between"] as const).map((at) => `[data-part="row"][data-justify="${at}"]{justify-content:${ends[at]}}`),
  `[data-part="divider"]{flex:none;align-self:stretch;height:1px;margin:0;border:0;background-color:${ref("color", panel.card.divider)}}`,
  `[data-part="row"]>[data-part="divider"]{width:1px;height:auto}`,
  `[data-part="text"]{margin:0;min-width:0}`,
  ...(Object.keys(writing) as Writing[]).map((kind) => `[data-part="text"][data-kind="${kind}"]{${written(writing[kind])}}`),
  `[data-part="readout"]{display:flex;flex:none;flex-direction:column;gap:${px(readout.gap)}}`,
  `[data-part="readout"] [data-part="caption"]{${written(readout.label)}}`,
  `[data-part="readout"] [data-part="note"]{${written(readout.note)}}`,
  ...(Object.keys(readout.sizes) as ReadoutSize[]).map((size) => `[data-part="readout"][data-size="${size}"] [data-part="value"]{${written(readout.sizes[size])}}`),
  `[data-part="named"]{display:inline-flex;flex:none;flex-direction:column;align-items:flex-start;gap:${px(field.gap)}}`,
  `[data-part="named"] [data-part="caption"]{${written(field.label)}}`,
];

const TREE = `[data-slot="tree"]`;
const L = `:is([data-slot="listbox"],[data-part="list"],${TREE})`;
const LR = `:is([data-slot="listbox-item"],[data-part="list-row"],[data-slot="tree-label"])`;
const still = `:not([data-disabled],:disabled)`;
const cut = `min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap`;

const lists = [
  `${L}{display:flex;flex-direction:column;gap:${px(list.gap)};min-width:0;margin:0;padding:0;outline:0;list-style:none}`,
  `[data-part="list"]>li{display:flex;min-width:0}`,
  `${LR}{box-sizing:border-box;display:flex;align-items:center;gap:${px(list.inner)};width:100%;min-width:0;margin:0;padding:${px(list.padY)} ${px(list.padX)};border:0;outline:0;border-radius:${ref("radius", list.radius)};text-align:start;cursor:default;user-select:none;-webkit-tap-highlight-color:transparent}`,
  filled(LR, list.row),
  filled(`${LR}[data-selected]`, list.chosen),
  `${LR}:is([data-disabled],:disabled){opacity:${state.disabled}}`,
  layered(LR),
  hovered(layer(`${LR}:hover${still}`, state.hover)),
  layer(`${LR}:active${still}`, state.pressed),
  ...outlined(LR, list.row, { focus: ":focus-visible" }),
  `${LR} [data-slot="listbox-item-icon"]{display:flex}`,
  `${LR} [data-part="icon"]{color:${ref("color", list.icon)}}`,
  `${LR} [data-part="row-words"]{display:flex;flex:1;flex-direction:column;min-width:0}`,
  `${LR} [data-part="row-label"]{${cut};${written(list.label)}}`,
  `${LR} [data-part="row-description"]{${cut};${written(list.description)}}`,
  `${LR} [data-part="row-meta"]{flex:none;margin-left:${px(list.trail - list.inner)};${written(list.meta)}}`,
];

const trees = [
  `${TREE} :is([data-slot="tree-item"],[data-slot="tree-group"]){display:flex;flex-direction:column;gap:${px(list.gap)};min-width:0;margin:0;padding:0;outline:0;list-style:none}`,
  `${TREE} [data-slot="tree-label"]{padding-left:calc(${px(list.padX)} + (var(--tree-level) - 1)*${px(tree.indent)})}`,
  ...outlined(`${TREE} [data-slot="tree-item"]:focus-visible>[data-slot="tree-label"]`, list.row, { focus: "*" }),
  `${TREE} [data-slot="tree-indicator"]{display:flex;flex:none;width:${px(control.sizes.md.icon)};color:${ref("color", tree.arrow)};transition:rotate ${motion.slide}ms ${ease}}`,
  `${TREE} [data-slot="tree-indicator"][data-expanded]{rotate:90deg}`,
  `@media (prefers-reduced-motion:reduce){${TREE} [data-slot="tree-indicator"]{transition:none}}`,
];

const SA = `[data-slot="scroll-area"]`;
const SB = `[data-slot="scroll-area-scrollbar"]`;
const more = (edge: "start" | "end") => `min(${px(scroll.fade)},var(--scroll-area-overflow-y-${edge}))`;

const scrolls = [
  `${SA}{position:relative;display:flex;flex-direction:column;min-width:0;min-height:0}`,
  ...(Object.keys(scroll.sizes) as ScrollSize[]).map((size) => `${SA}[data-size="${size}"]{max-height:${px(scroll.sizes[size])}}`),
  `${SA} [data-slot="scroll-area-viewport"]{flex:1 1 auto;width:100%;min-height:0;outline:0;--scroll-area-overflow-y-start:inherit;--scroll-area-overflow-y-end:inherit;mask-image:linear-gradient(to bottom,transparent,#000 ${more("start")},#000 calc(100% - ${more("end")}),transparent)}`,
  `${SA}[data-overflow-y] [data-slot="scroll-area-content"]{padding-right:${px(scroll.thumb + 2 * scroll.inset)}}`,
  `${SB}{box-sizing:border-box;width:${px(scroll.thumb + 2 * scroll.inset)};padding:${px(scroll.inset)};opacity:0;transition:opacity ${motion.slide}ms ${ease}}`,
  `${SB}[data-visible]{opacity:1}`,
  `${SB} [data-slot="scroll-area-thumb"]{width:100%;border-radius:${ref("radius", "full")};background-color:${ref("color", scroll.rest)}}`,
  `${SB} [data-slot="scroll-area-thumb"]:is(:hover,[data-dragging]){background-color:${ref("color", scroll.held)}}`,
  ...outlined(`${SA} [data-slot="scroll-area-viewport"]`, { text: "text" }, { focus: ":focus-visible" }),
];

/** In a card a list reaches into the padding by the padding of its rows, so that their words stand in line with the name of the card. */
const reaching = `:is([data-part="card-body"],[data-part="group-body"])>:is(${L},${SA}:has(${L}))`;
const reached = [`${reaching}{margin-left:${px(-list.padX)};margin-right:${px(-list.padX)}}`];

/** A panel that hangs over the page. It fades and grows out of what opened it, and goes faster than it came. */
const floating = (float: string, { enter, exit, scale }: { enter: number; exit: number; scale: number } = motion.float) => {
  const { look, shadow } = panel.float;
  const shadows = shadow.layers.map((layer) => `0 ${px(layer.y)} ${px(layer.blur)} ${at(ref("color", shadow.color), layer.alpha)}`);
  const hidden = `${float}:is([data-starting-style],[data-ending-style])`;
  return [
    `${float}{box-sizing:border-box;border:0;outline:0;border-radius:${ref("radius", panel.radius)};box-shadow:${[line(look.edge, edgeOf(look.edge).rest), ...shadows].join(",")};transform-origin:var(--transform-origin);transition:opacity ${enter}ms ${ease},scale ${enter}ms ${ease}}`,
    filled(float, look),
    `${hidden}{opacity:0;scale:${scale}}`,
    `${float}[data-ending-style]{transition-duration:${exit}ms}`,
    `${float}[data-instant]{transition:none}`,
    `@media (prefers-reduced-motion:reduce){${hidden}{scale:none}}`,
  ];
};

const MC = `:is([data-slot="menu-content"],[data-slot="select-content"],[data-slot="combobox-content"])`;
const CL = `[data-slot="command-list"]`;
/** What holds the rows of a menu: a float, or the list of a command palette. */
const MR = `:is(${MC},${CL})`;
const rowsOf = (content: string) =>
  `${content} :is([data-slot="menu-item"],[data-slot="menu-checkbox-item"],[data-slot="menu-trigger"],[data-slot="select-item"],[data-slot="combobox-item"],[data-slot="command-item"])`;
const shortcut = `:is([data-slot="menu-shortcut"],[data-slot="command-shortcut"])`;
const check = `:is([data-slot="select-item-indicator"],[data-slot="combobox-item-indicator"])`;
const trailing = `:is(${shortcut},${check},[data-part="label"]~[data-part="icon"])`;
const groupLabel = `:is([data-slot="menu-group-label"],[data-slot="command-group-label"])`;
const none = `:is([data-slot="combobox-empty"],[data-slot="command-empty"])`;
const R = rowsOf(MR);
/** The room around what a list says when it has no rows: that of the name in a row, `pad` inside what holds it, after an icon if the row is `led` by one. */
const blank = (size: MenuSize, pad: number, led = false) => {
  const box = boxed(size);
  return `padding:${px(pad + (box.height - text[box.text].line) / 2)} ${px(pad + box.padX + box.labelPad + (led ? box.icon + box.gap : 0))}`;
};
const lit = `:is([data-highlighted],[data-open]):not([data-disabled])`;

const menus = [
  `[data-slot="menu-context-trigger"]{display:contents}`,
  ...floating(MC),
  `${MC}{min-width:max(${px(menu.minWidth)},var(--anchor-width,0px));max-height:var(--available-height);padding:${px(menu.pad)};overflow-y:auto}`,
  `${R}{box-sizing:border-box;display:flex;align-items:center;border-radius:${px(within(menu.pad))};outline:0;white-space:nowrap;cursor:default;user-select:none}`,
  filled(R, menu.item),
  filled(`${R}[data-destructive]`, menu.danger),
  `${R}:is([data-disabled],[data-pending]){opacity:${state.disabled}}`,
  layered(R),
  layer(`${R}${lit}`, state.hover),
  layer(`${R}${lit}:active`, state.pressed),
  ...outlined(rowsOf(`:is([data-slot="menu-content"],[data-slot="select-content"])[data-modality="keyboard"]`), menu.item, { focus: "[data-highlighted]" }),
  `${R} [data-part="label"]{flex:1}`,
  `${R} :is([data-slot="menu-item-indicator"],${check},[data-slot="select-item-icon"],[data-slot="command-item-icon"]){display:flex}`,
  `${R} [data-slot="menu-item-indicator"][data-unchecked]{visibility:hidden}`,
  `${R} ${shortcut}{${type(menu.shortcut.text, menu.shortcut.weight)}}`,
  `${R}:not(${lit},[data-destructive]) :is(${shortcut},[data-part="label"]~[data-part="icon"]){color:${ref("color", menu.shortcut.color)}}`,
  `${MR} ${groupLabel}{${written(menu.group)}}`,
  `${none}{${written(menu.empty)}}`,
  `${none}:not([data-empty],[data-loading]){display:none}`,
  `[data-slot="combobox-empty"]{${blank(select.rows, 0)}}`,
  `${MC} [data-slot="menu-separator"]{height:1px;margin:${px(menu.pad)} -${px(menu.pad)};background-color:${ref("color", menu.separator)}}`,
  ...menu.sizes.flatMap((size) => {
    const box = boxed(size);
    const here = `${MR}[data-size="${size}"]`;
    const start = box.padX + box.labelPad;
    const led = box.icon + box.gap;
    return [
      ...sized(rowsOf(here), box, menu.weight),
      `${rowsOf(here)} ${trailing}{margin-left:${px(menu.trail - box.gap)}}`,
      `${rowsOf(here)}[data-inset] [data-part="label"]{margin-left:${px(led)}}`,
      `${here} ${groupLabel}{padding:${px(box.gap + 2)} ${px(start)} ${px(box.gap)}}`,
      `${here} ${groupLabel}[data-inset]{padding-left:${px(start + led)}}`,
    ];
  }),
];

const menubars = [`[data-slot="menubar"]{display:inline-flex;flex:none;align-items:center;gap:${px(menubar.gap)}}`];

const BG = `[data-part="badge"]`;

const badges = [
  `${BG}{box-sizing:border-box;display:inline-flex;flex:none;align-items:center;justify-content:center;gap:${px(badge.gap)};min-width:${px(badge.height)};height:${px(badge.height)};padding:0 ${px(badge.padX)};border-radius:${ref("radius", badge.radius)};white-space:nowrap;${written(badge.words)}}`,
  filled(BG, badge.look),
  `${BG} [data-part="label"]{padding:0 ${px(badge.labelPad)}}`,
  `${BG}:not([data-tone]) [data-part="label"]{padding:0}`,
  `${BG} [data-part="badge-dot"]{flex:none;width:${px(badge.dot)};height:${px(badge.dot)};border-radius:${ref("radius", "full")}}`,
  `[data-part="card-action"]:has(>${BG}:last-child){margin-right:0}`,
  ...(Object.keys(badge.tones) as BadgeTone[]).map((tone) => `${BG}[data-tone="${tone}"] [data-part="badge-dot"]{background-color:${ref("color", badge.tones[tone])}}`),
];

const ST = `[data-slot="select-trigger"]`;
const picked = (trigger: string, look: Look) => [filled(trigger, look), ...outlined(trigger, look, { hover: ":hover:not([data-disabled])", focus: ":is(:focus-visible,[data-open])" })];

const selects = [
  `${ST}{box-sizing:border-box;display:flex;align-items:center;width:100%;margin:0;border:0;outline:0;border-radius:${ref("radius", field.input.radius)};text-align:start;cursor:default;user-select:none;touch-action:manipulation;-webkit-tap-highlight-color:transparent}`,
  `${ST} [data-slot="select-value-icon"]{display:flex}`,
  `${ST} [data-slot="select-value-icon"]:empty{display:none}`,
  `${ST} [data-part="icon"]{color:${ref("color", field.input.icon)}}`,
  `${ST} [data-slot="select-value"]{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}`,
  `${ST} [data-slot="select-value"][data-placeholder]{color:${ref("color", field.input.placeholder)}}`,
  ...field.input.sizes.flatMap((size) => [
    ...sized(`${ST}[data-size="${size}"]`, boxed(size), field.input.weight),
    `${ST}[data-size="${size}"][data-inset]:not(:has([data-slot="select-value-icon"]:not(:empty))) [data-slot="select-value"]{margin-left:${px(boxed(size).icon + boxed(size).gap)}}`,
  ]),
  ...picked(ST, field.input.looks.valid),
  ...picked(`${F}[data-invalid] ${ST}`, field.input.looks.invalid),
  `:is([data-slot="select-content"],[data-slot="combobox-content"]){min-width:calc(var(--anchor-width,0px) + ${px(2 * menu.pad)})}`,
  `${G} [data-slot="combobox-trigger"]{display:flex;margin:0;padding:0;border:0;outline:0;background:none;cursor:default}`,
];

const TT = `[data-slot="tooltip-content"]`;

const tooltips = [
  ...floating(TT),
  `${TT}{display:flex;align-items:baseline;gap:${px(tooltip.gap)};max-width:${px(tooltip.maxWidth)};padding:${px(tooltip.padY)} ${px(tooltip.padX)};${written(tooltip.words)}}`,
  `${TT} [data-slot="tooltip-shortcut"]{color:${ref("color", tooltip.shortcut)}}`,
];

const PC = `[data-slot="popover-content"]`;

const popovers = [
  ...floating(PC),
  `${PC}{display:flex;flex-direction:column;gap:${px(popover.gap)};max-width:${px(popover.maxWidth)};padding:${px(popover.pad)};${type(writing.body.text, writing.body.weight)}}`,
  `${PC} [data-slot="popover-title"]{margin:0;${written(popover.title)}}`,
];

const DC = `:is([data-slot="dialog-content"],[data-slot="alert-dialog-content"])`;
const DB = `:is([data-slot="dialog-backdrop"],[data-slot="alert-dialog-backdrop"])`;
const fading = `opacity ${motion.dialog.enter}ms ${ease}`;

const dialogs = [
  ...floating(DC, motion.dialog),
  `${DC}{inset:0;margin:auto;height:fit-content;display:flex;flex-direction:column;gap:${px(dialog.gap)};width:min(${px(dialog.width)},100% - ${px(2 * dialog.margin)});max-height:calc(100% - ${px(2 * dialog.margin)});padding:${px(dialog.pad)};${type(writing.body.text, writing.body.weight)}}`,
  `${DC} [data-part="dialog-close"]{position:absolute;top:${px(dialog.pad + (text[dialog.title.text].line - control.sizes.sm.height) / 2 + capped(dialog.title))};right:${px(dialog.pad - boxed("sm").padX)};display:flex}`,
  `${DC}:has([data-part="dialog-close"]) [data-part="dialog-words"]{padding-right:${px(control.sizes.sm.height + dialog.gap)}}`,
  `${DC} [data-part="dialog-words"]{display:flex;flex-direction:column;gap:${px(dialog.actions.gap / 2)}}`,
  `${DC} :is([data-slot="dialog-title"],[data-slot="alert-dialog-title"]){margin:${px(capped(dialog.title))} 0 0;${written(dialog.title)}}`,
  `${DC} :is([data-slot="dialog-description"],[data-slot="alert-dialog-description"]){margin:0;${written(dialog.description)}}`,
  `${DC} [data-part="dialog-body"]{min-height:0;overflow-y:auto}`,
  `${DC} [data-part="dialog-actions"]{display:flex;justify-content:flex-end;gap:${px(dialog.actions.gap)}}`,
  `${DB}{position:fixed;inset:0;background-color:${at(ref("color", dialog.backdrop.color), dialog.backdrop.alpha)};transition:${fading}}`,
  `${DB}:is([data-starting-style],[data-ending-style]){opacity:0}`,
  `${DB}[data-ending-style]{transition-duration:${motion.dialog.exit}ms;pointer-events:none}`,
];

const PAL = `[data-slot="dialog-content"][data-part="palette"]`;
const paletteRow = boxed(command.rows);

const palettes = [
  `${PAL}{margin-top:${px(command.top)};gap:0;width:min(${px(command.width)},100% - ${px(2 * dialog.margin)});max-height:calc(100% - ${px(command.top + dialog.margin)});padding:0}`,
  `${PAL} [data-slot="dialog-title"]{position:absolute;width:1px;height:1px;margin:0;overflow:hidden;clip-path:inset(50%);white-space:nowrap}`,
  `${PAL} [data-slot="command"]{display:flex;flex-direction:column;min-height:0}`,
  `${PF}{box-sizing:border-box;display:flex;flex:none;align-items:center;cursor:text}`,
  ...sized(PF, { ...paletteRow, height: control.sizes[command.field].height, padX: menu.pad + paletteRow.padX }, menu.weight),
  `${PAL} ${CL}{box-sizing:border-box;min-height:0;overflow-y:auto;max-height:${px(command.list)};padding:${px(menu.pad)};scroll-padding-block:${px(menu.pad)};border-top:1px solid ${ref("color", menu.separator)}}`,
  `${PAL} ${CL}:empty{display:none}`,
  `${PAL} [data-slot="command-empty"]{${blank(command.rows, menu.pad, true)};border-top:1px solid ${ref("color", menu.separator)}}`,
];

const TR = `[data-slot="toast-region"]`;
const T = `[data-slot="toast"]`;
const { stack } = toast;

const toasts = [
  `${TR}{position:fixed;inset:auto ${px(toast.margin)} ${px(toast.margin)} auto;width:min(${px(toast.width)},100% - ${px(2 * toast.margin)});height:var(--toast-front-height);margin:0;padding:0;border:0;background:none;overflow:visible}`,
  `${TR}[data-expanded]{height:calc(var(--toast-stack-height) + (var(--toast-count) - 1)*${px(stack.gap)})}`,
  `${TR} [data-slot="toast-list"]{margin:0;padding:0;list-style:none}`,
  ...floating(T, { enter: motion.toast, exit: motion.toast, scale: 1 }),
  `${T}{--y:calc(var(--toast-index)*-${px(stack.peek)});position:absolute;inset:auto 0 0;z-index:calc(100 - var(--toast-index));display:flex;align-items:center;gap:${px(toast.gap)};height:var(--toast-height);padding:${px(toast.padY)} ${px(toast.padX)};overflow:hidden;translate:var(--toast-swipe-x,0px) calc(var(--y) + var(--toast-swipe-y,0px));scale:calc(1 - var(--toast-index)*${stack.shrink});transform-origin:50% 100%;transition:translate ${motion.toast}ms,scale ${motion.toast}ms,opacity ${motion.toast}ms,height ${motion.toast}ms;user-select:none;touch-action:none}`,
  `${T}:not([data-front],[data-expanded]){height:var(--toast-front-height)}`,
  `${T}[data-expanded]{--y:calc(-1*(var(--toast-offset) + var(--toast-index)*${px(stack.gap)}));scale:1}`,
  `${T}:is([data-starting-style],[data-swiping]){transition:none}`,
  `${T}[data-starting-style][data-front]{--y:100%}`,
  `${T}:is([data-starting-style]:not([data-front]),[data-ending-style]){opacity:0}`,
  `@media (prefers-reduced-motion:reduce){${T}{transition-property:opacity}}`,
  `${T} [data-part="toast-words"]{flex:1;min-width:0;display:flex;flex-direction:column}`,
  `${T} [data-slot="toast-title"]{${written(toast.title)}}`,
  `${T} [data-slot="toast-description"]{${written(toast.description)}}`,
  `${T} [data-part="toast-dot"]{flex:none;width:${px(toast.dot)};height:${px(toast.dot)};border-radius:${ref("radius", "full")}}`,
  ...Object.entries(toast.tones).map(([tone, tint]) => `${T}[data-type="${tone}"] [data-part="toast-dot"]{background-color:${ref("color", tint)}}`),
];

const CH = `[data-part="choice"]`;
const mark = `${CH} :is([data-slot="checkbox"],[data-slot="radio"],[data-slot="switch"])`;
const on = `:is([data-checked],[data-indeterminate])`;
const thumb = choice.mark - 2 * choice.switch.inset;

const choices = [
  `${CH}{position:relative;display:inline-flex;align-items:flex-start;gap:${px(choice.gap)};cursor:default;user-select:none;touch-action:manipulation;-webkit-tap-highlight-color:transparent;${written(choice.label)}}`,
  `${CH}:has([data-disabled]){opacity:${state.disabled}}`,
  `${CH} [data-part="words"]{display:flex;flex-direction:column;min-width:0}`,
  `${CH} [data-part="description"]{${written(choice.description)}}`,
  `[data-part="choices"]{display:flex;flex-direction:column;gap:${px(choice.group.gap)}}`,
  `[data-part="choices"] [data-part="caption"]{${written(valueControl.label)}}`,
  `${mark}{box-sizing:border-box;position:relative;display:inline-flex;flex:none;align-items:center;justify-content:center;width:${px(choice.mark)};height:${px(choice.mark)};margin:${px((text[choice.label.text].line - choice.mark) / 2)} 0;padding:0;border:0;outline:0;font:inherit;cursor:inherit}`,
  layered(mark),
  hovered(layer(`${CH}:hover :is([data-slot="checkbox"],[data-slot="radio"],[data-slot="switch"]):not([data-disabled])`, state.hover)),
  filled(mark, choice.off),
  ...outlined(mark, choice.off, { hover: `${CH}:hover :not([data-disabled])`, focus: ":focus-visible" }),
  filled(`${mark}${on}`, choice.on),
  ...outlined(`${mark}${on}`, choice.on, { focus: ":focus-visible" }),
  `${CH} [data-slot="checkbox"]{border-radius:${ref("radius", choice.checkbox.radius)}}`,
  `${CH} [data-slot="checkbox-indicator"]{display:flex}`,
  `${CH} [data-slot="checkbox-indicator"] [data-part="icon"]{width:${px(choice.checkbox.check)};height:${px(choice.checkbox.check)};stroke-width:${choice.checkbox.stroke}}`,
  `${CH} :is([data-slot="radio"],[data-slot="switch"],[data-slot="radio-indicator"],[data-slot="switch-thumb"]){border-radius:${ref("radius", "full")}}`,
  `${CH} [data-slot="radio-indicator"]{width:${px(choice.radio.dot)};height:${px(choice.radio.dot)};background-color:currentColor}`,
  `${CH} [data-slot="switch"]{justify-content:flex-start;width:${px(choice.switch.width)};padding:0 ${px(choice.switch.inset)};transition:background-color ${motion.slide}ms ${ease}}`,
  `${CH} [data-slot="switch-thumb"]{width:${px(thumb)};height:${px(thumb)};background-color:currentColor;transition:translate ${motion.slide}ms ${glide}}`,
  `${CH} [data-slot="switch-thumb"][data-checked]{translate:${px(choice.switch.width - 2 * choice.switch.inset - thumb)} 0}`,
  `@media (prefers-reduced-motion:reduce){${CH} [data-slot="switch-thumb"]{transition:none}}`,
];

const TL = `[data-slot="tabs-list"]`;
const TAB = `[data-slot="tabs-tab"]`;
const TI = `[data-slot="tabs-indicator"]`;
const TP = `[data-slot="tabs-panel"]`;
const shut = `:not([data-disabled],[data-selected])`;
const drawn = `border-radius:${ref("radius", "full")};background-color:${ref("color", tabs.mark)}`;

/** Where the rule and the line on it lie: under a row of tabs, and beside a column of them. `long` runs along the tabs. */
const laid = {
  horizontal: {
    flow: "row",
    stand: `0 0 ${px(tabs.stand)}`,
    rule: "0 -1px",
    from: "left",
    long: "width",
    side: "bottom",
    short: "height",
    shown: (start: string, end: string) => `0 ${end} 0 ${start}`,
  },
  vertical: {
    flow: "column",
    stand: `0 ${px(tabs.stand)} 0 0`,
    rule: "-1px 0",
    from: "top",
    long: "height",
    side: "right",
    short: "width",
    shown: (start: string, end: string) => `${start} 0 ${end} 0`,
  },
} as const satisfies Record<Orientation, Record<string, string | ((start: string, end: string) => string)>>;

/**
 * The line is drawn by the open tab until the indicator knows where that tab is. From then on the indicator draws it, and slides to the tab that opens.
 * The indicator lies along the whole rule, and shows only the part of itself that is at the open tab. So the line slides without anything changing its place or its size.
 */
const tabbed = [
  `[data-slot="tabs"]{display:flex;flex-direction:column;gap:${px(tabs.panelGap)}}`,
  `[data-slot="tabs"][data-orientation="vertical"]{flex-direction:row}`,
  `${TL}{position:relative;display:flex;flex:none;gap:${px(tabs.gap)}}`,
  ...pressable(TAB, shut, ref("radius", tabs.radius)),
  `${TAB}[data-orientation="vertical"]{justify-content:flex-start}`,
  filled(TAB, tabs.rest),
  `${TAB}:is(:hover,:active)${shut}{color:${ref("color", tabs.open.text)}}`,
  filled(`${TAB}[data-selected]`, tabs.open),
  `${TAB}[data-disabled]{opacity:${state.disabled}}`,
  ...outlined(TAB, tabs.open, { focus: ":focus-visible" }),
  ...tabs.sizes.flatMap((size) => sized(`${TL}[data-size="${size}"] ${TAB}`, tabBox(size), tabs.weight)),
  `${TI}{position:absolute;pointer-events:none;background-color:${ref("color", tabs.mark)};transition:clip-path ${motion.slide}ms ${glide}}`,
  `${TI}:not([data-visible]){display:none}`,
  `${TL}:not(:has(${TI}[data-visible])) ${TAB}[data-selected]::after{content:"";position:absolute;${drawn}}`,
  ...orientations.flatMap((orientation) => {
    const { flow, stand, rule, from, long, side, short, shown } = laid[orientation];
    const [start, size] = [`var(--active-tab-${from})`, `var(--active-tab-${long})`];
    const here = `[data-orientation="${orientation}"]`;
    return [
      `${TL}${here}{flex-direction:${flow};padding:${stand};box-shadow:inset ${rule} ${ref("color", tabs.rule)}}`,
      `${TI}${here}{${from}:0;${long}:100%;${side}:0;${short}:${px(tabs.line)};clip-path:inset(${shown(start, `calc(100% - ${start} - ${size})`)} round ${px(tabs.line / 2)})}`,
      `${TAB}${here}::after{${from}:0;${long}:100%;${side}:${px(-tabs.stand)};${short}:${px(tabs.line)}}`,
    ];
  }),
  `${TI}[data-activation-direction="none"]{transition:none}`,
  `@media (prefers-reduced-motion:reduce){${TI}{transition:none}}`,
  `${TP}{flex:1;min-width:0;border-radius:${ref("radius", tabs.radius)}}`,
  ...outlined(TP, tabs.open, { focus: ":focus-visible" }),
  `${TP}:focus-visible{outline-offset:${px(tabs.stand)}}`,
];

const TB = `[data-slot="toolbar"]`;
const rod = `[data-slot="toolbar-separator"]`;

/** A separator runs across its toolbar: it stands up in a row and lies down in a column. */
const toolbars = [
  `${TB}{display:inline-flex;flex:none;align-items:center;gap:${px(toolbar.gap)}}`,
  `${TB}[data-orientation="vertical"]{flex-direction:column}`,
  `${TB} ${rod}{flex:none;align-self:stretch;background-color:${ref("color", toolbar.separator)}}`,
  `${TB} ${rod}[data-orientation="vertical"]{width:1px}`,
  `${TB} ${rod}[data-orientation="horizontal"]{height:1px}`,
  ...sizes.map((size) => `${TB}[data-size="${size}"] ${rod}{margin:${px(clearance(size))}}`),
];

const CO = `[data-slot="collapsible"]`;
const CT = `[data-slot="collapsible-trigger"]`;
const CP = `[data-slot="collapsible-panel"]`;
/** How far the line and the ring of keyboard focus reach out of a control. What is cut off at its edge keeps this much room, so they are never cut. */
const reach = focus.gap + focus.line + focus.ring;

const collapsibles = [
  `${CO}{display:flex;flex-direction:column;min-width:0}`,
  `${CO}[data-disabled]{opacity:${state.disabled}}`,
  `${CO} [data-part="collapsible-head"]{display:flex;margin:0}`,
  `${CT}{box-sizing:border-box;display:flex;flex:1;align-items:center;justify-content:space-between;gap:${px(collapsible.gap)};min-width:0;min-height:${px(control.sizes[collapsible.head].height)};margin:0;padding:0;border:0;border-radius:${ref("radius", "sm")};background:none;text-align:start;cursor:default;user-select:none;-webkit-tap-highlight-color:transparent;${written(collapsible.title)}}`,
  `${CT} [data-part="label"]{${cut}}`,
  hovered(`${CT}:hover:not([data-disabled]){color:${ref("color", collapsible.lit)}}`),
  ...outlined(CT, { text: collapsible.lit }, { focus: ":focus-visible" }),
  `${CT}:focus-visible{outline-offset:${px(focus.gap)}}`,
  `${CT} [data-part="icon"]{width:${px(control.sizes[collapsible.head].icon)};height:${px(control.sizes[collapsible.head].icon)};color:${ref("color", collapsible.arrow)};transition:rotate ${motion.slide}ms ${ease}}`,
  `${CT}[data-open] [data-part="icon"]{rotate:180deg}`,
  `${CP}{height:var(--collapsible-panel-height);margin:0 ${px(-reach)} ${px(-reach)};overflow:hidden;transition:height ${motion.slide}ms ${ease}}`,
  `${CP}:is([data-starting-style],[data-ending-style]){height:0}`,
  `@media (prefers-reduced-motion:reduce){${CO} :is(${CP},${CT} [data-part="icon"]){transition:none}}`,
  `${CO} [data-part="collapsible-body"]{display:flex;flex-direction:column;gap:${px(gaps[panel.card.body])};min-width:0;padding:${px(collapsible.gap)} ${px(reach)} ${px(reach)}}`,
];

const RZ = `[data-slot="resizable"]`;
const RH = `[data-slot="resizable-handle"]`;
const marked = edgeOf(split.mark);

/** A part of a split is filled by what it holds. The line on a handle stops short of the corners of the panels beside it. */
const splits = [
  `${RZ}{width:100%;height:100%;min-width:0;min-height:0}`,
  `[data-slot="resizable-panel"]{display:grid;grid-template:minmax(0,1fr)/minmax(0,1fr);min-width:0;min-height:0;overflow:hidden}`,
  `${RH}{position:relative;outline:0}`,
  `${RH}::after{content:"";position:absolute;inset:0;margin:auto;border-radius:${ref("radius", "full")};background-color:${at(ref("color", split.mark), marked.focus)};opacity:0;transition:opacity ${motion.slide}ms ${ease}}`,
  `${RH}:is([data-hovering],[data-dragging],:focus-visible):not([data-disabled])::after{opacity:1}`,
  `${RH}:is([data-dragging],:focus-visible)::after{background-color:${ref("color", split.mark)}}`,
  `${RH}[data-orientation="horizontal"]{width:${px(gaps[split.gap])}}`,
  `${RH}[data-orientation="horizontal"]::after{width:${px(split.line)};height:calc(100% - ${px(2 * radius[panel.radius])})}`,
  `${RH}[data-orientation="vertical"]{height:${px(gaps[split.gap])}}`,
  `${RH}[data-orientation="vertical"]::after{height:${px(split.line)};width:calc(100% - ${px(2 * radius[panel.radius])})}`,
];

const PR = `[data-slot="progress"]`;
const PI = `${PR} [data-part="fill"]`;
const SP = `[data-part="spinner"]`;
const { spinner } = progress;

/**
 * The fill of a bar is as long as the bar, and is moved out of it at the start by what is still to do. So it fills without changing its size.
 * The part that runs along a bar of which nobody knows how far it is starts before the bar and ends past it.
 */
const progresses = [
  `${PR}{display:grid;grid-template:"caption value" auto "track track" auto/1fr auto;align-items:center;gap:${px(progress.gap)} ${px(progress.gap * 2)};min-width:0}`,
  `${PR} [data-part="caption"]{${cut};${written(progress.label)}}`,
  `${PR} [data-part="value"]{${written(progress.value)}}`,
  `${PR} [data-slot="progress-track"]{grid-area:track;height:${px(progress.bar)};overflow:hidden;border-radius:${ref("radius", "full")};background-color:${ref("color", progress.track)}}`,
  `${PI}{display:block;height:100%;border-radius:${ref("radius", "full")};background-color:${ref("color", progress.fill)};translate:calc(var(--progress-value) - 100%) 0;transition:translate ${motion.slide}ms ${ease}}`,
  `${PR}[data-indeterminate] [data-part="fill"]{width:${progress.sweep * 100}%;animation:progress-sweep ${progress.turn}ms linear infinite}`,
  `@keyframes progress-sweep{from{translate:-100% 0}to{translate:${100 / progress.sweep}% 0}}`,
  `${SP}{box-sizing:border-box;display:block;flex:none;border:${px(spinner.stroke)} solid ${ref("color", progress.track)};border-top-color:currentColor;border-radius:50%;animation:spinner-turn ${spinner.turn}ms linear infinite}`,
  ...(Object.keys(spinner.sizes) as SpinnerSize[]).map((size) => `${SP}[data-size="${size}"]{width:${px(spinner.sizes[size])};height:${px(spinner.sizes[size])}}`),
  `@keyframes spinner-turn{to{rotate:360deg}}`,
  `@keyframes busy-fade{50%{opacity:${progress.faint}}}`,
  `@media (prefers-reduced-motion:reduce){${PI}{transition:none}${PR}[data-indeterminate] [data-part="fill"]{width:100%;translate:none;animation:busy-fade ${progress.turn}ms ease-in-out infinite}${SP}{border-color:currentColor;animation:busy-fade ${progress.turn}ms ease-in-out infinite}}`,
];

const EM = `[data-part="empty"]`;

const empties = [
  `${EM}{box-sizing:border-box;display:flex;flex:1 1 auto;flex-direction:column;align-items:center;justify-content:center;gap:${px(empty.gap)};min-width:0;padding:${px(empty.pad)};text-align:center}`,
  `${EM}>[data-part="icon"]{width:${px(empty.icon)};height:${px(empty.icon)};color:${ref("color", empty.tone)}}`,
  `${EM} [data-part="empty-words"]{display:flex;flex-direction:column;max-width:${px(empty.maxWidth)}}`,
  `${EM} [data-part="empty-title"]{margin:0;${written(empty.title)}}`,
  `${EM} [data-part="empty-description"]{margin:0;${written(empty.description)}}`,
];

/** The whole system as one stylesheet: the tokens of the core, and each component drawn from its contract. */
export const systemCss = [
  tokens,
  icon,
  ...buttons,
  ...fields,
  ...numbers,
  ...segments,
  ...valueControls,
  ...knobs,
  ...faders,
  ...meters,
  ...cards,
  ...layouts,
  ...lists,
  ...trees,
  ...scrolls,
  ...reached,
  ...menus,
  ...menubars,
  ...badges,
  ...selects,
  ...tooltips,
  ...popovers,
  ...choices,
  ...dialogs,
  ...palettes,
  ...toasts,
  ...tabbed,
  ...toolbars,
  ...collapsibles,
  ...splits,
  ...progresses,
  ...empties,
  unmoved,
].join("\n");
