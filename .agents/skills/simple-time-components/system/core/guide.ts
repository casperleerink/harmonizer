import type { ControlSize } from "./control";
import type { Gap } from "./layout";
import type { Color, Radius, Weight } from "./tokens";
import type { Writing } from "./writing";

/** What each choice is for, in words. The guide for a reader is drawn from this and from the values themselves, so the two cannot drift apart. */
export const meaning = {
  color: {
    frame: "The page itself, behind everything.",
    surface: "A panel on the page: a card, a menu, a dialog.",
    well: "What is sunk in: a field, a switch that is off. Also the shadow under a float.",
    raised: "What stands up to be pressed or dragged: a button, a grip, the chosen segment.",
    ink: "The one bright thing: the main button, the line of a value, what is on.",
    onInk: "Text and icons on ink.",
    text: "What is read.",
    textSecondary: "What names or explains: captions, descriptions, what is not chosen.",
    textMuted: "The quietest text that is still readable: a hint under a field.",
    border: "A line between parts, and the empty part of a track.",
    sound: "A level that is safe, and a thing that went well.",
    hot: "A level that is close to too loud, and a warning.",
    danger: "Too loud, wrong, or not to be undone.",
  },
  weight: {
    regular: "Text that is read.",
    medium: "Names, values and everything on a control.",
    semibold: "Titles and big figures.",
  },
  writing: {
    display: "One big figure that a card is about.",
    title: "The name of a dialog or a page.",
    heading: "The name of a part: a card, a popover, a toast.",
    body: "What there is to read.",
    quiet: "Body text that only explains.",
    caption: "The name of a value or a control.",
    value: "A value that is read: small and bright.",
    note: "Small print under something.",
  },
  gap: {
    xs: "Between the parts of one thing, like an icon and its name.",
    sm: "Between things that act together, like the buttons of a row.",
    md: "Between things that stand on their own, like fields or knobs.",
    lg: "Between groups of them.",
  },
  radius: {
    sm: "A small box inside something: a tab, a checkbox, a typed value.",
    md: "A field.",
    lg: "A panel: a card, a menu, a dialog.",
    full: "What is pressed or slid: a button, a segmented control, a switch, a track.",
  },
  control: {
    sm: "In a toolbar or the head of a card.",
    md: "The usual size.",
    lg: "The one thing a page is about, and what a finger presses.",
  },
} as const satisfies {
  color: Record<Color, string>;
  weight: Record<Weight, string>;
  writing: Record<Writing, string>;
  gap: Record<Gap, string>;
  radius: Record<Radius, string>;
  control: Record<ControlSize, string>;
};

/**
 * Every component of the system and what it is for. Each implementation makes all of them, under these names.
 * Which one to take is decided here, by what the thing is to the person using it, and not by how it looks.
 */
export const components = {
  button: "One action, named by a word or by an icon. In a group of buttons one is primary: what the person most likely wants.",
  toggle: "Something that is on or off and shows it by staying pressed, like mute or bypass.",
  segmentedControl: "One of two to five choices that are all in view, like a mode.",
  knob: "A value that is turned: a parameter of a sound, where room is tight.",
  fader: "A value that is slid: a level, or a parameter that needs a long and exact travel. It can show the level behind it.",
  meter: "A level that is only shown: how loud, how much is taken away, how much of something is used.",
  readout: "A value that is only read, under its name.",
  badge: "A word or a count on a thing: the state it is in, or how many it holds.",
  progress: "That a task is under way: a bar when it is known how far it is or the task has a name, a spinner when there is only room to say it is busy.",
  emptyState: "What a place says when it holds nothing, and the one thing to do about it.",
  textField: "One line of typed text.",
  textArea: "Several lines of typed text, like a note.",
  numberField: "A number that has to be exact: typed, stepped, or changed by dragging its name.",
  select: "One of a short list of options that need not all be in view.",
  combobox: "One of a long list of options, found by typing.",
  checkbox: "A setting that is on or off, among others that can be on together.",
  switch: "A setting that is on or off and takes effect at once.",
  radioGroup: "One of a few options that are written out, one under the other.",
  tabs: "Views of the same place, one in view at a time.",
  toolbar: "Controls that act on the same thing, in one row.",
  card: "A part of the page with a name of its own: one device, or one group of settings.",
  collapsible: "A part of a card or a page that folds away under its name, for what is not needed all the time.",
  split: "Parts of a window side by side, with the gap between them dragged to give one of them more room.",
  layout: "Rows and stacks that keep what they hold the right distance apart, and the line between two parts.",
  text: "Words on their own, in one of the named text styles.",
  list: "Rows of things. Either one of them is chosen, or each one is pressed.",
  tree: "A list whose rows hold rows, like folders.",
  scrollArea: "A window on something that is too long to show whole.",
  menu: "The actions on a thing, behind a button or a right click.",
  menubar: "Every menu of an app in one row, at the top of its window.",
  popover: "A few controls that hang from the button that opened them.",
  tooltip: "The name of a control that shows only an icon, with its shortcut.",
  dialog: "A question or a short task that takes the page over until it is answered.",
  toast: "A few words on what just happened, that go away again.",
  commandPalette: "Every command of the app in one list, found by typing.",
} as const satisfies Record<string, string>;

export type Component = keyof typeof components;
