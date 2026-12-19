---
name: simple-time-components
description: "The components of the Simple Time design system (buttons, knobs, faders, meters, fields, menus, dialogs, lists and more), which one to use for what, and their source and examples. Use when building or changing any screen of a product that carries the Simple Time brand."
---

# Components

Drawn from the source by `bun run skills`. Change the source, not this file.

A screen is built from these components and from nothing else.

- Take a component for what the thing is to the person using it, by the table below, and not for how it looks.
- A component is not styled from outside. Its sizes, colours and distances are choices among the values it offers. The values themselves are in the `simple-time-foundations` skill.
- When a screen needs what the system does not have, the system gets it: first the value or the rule in `system/core`, then the component. A screen does not work around the system.
- `system` in this skill is the source of the system, and `examples` are whole screens built with it. A project copies `system` into its own source once, and from then on reads and changes its own copy.

| Component | What it is for |
|---|---|
| Button | One action, named by a word or by an icon. In a group of buttons one is primary: what the person most likely wants. |
| Toggle | Something that is on or off and shows it by staying pressed, like mute or bypass. |
| Segmented control | One of two to five choices that are all in view, like a mode. |
| Knob | A value that is turned: a parameter of a sound, where room is tight. |
| Fader | A value that is slid: a level, or a parameter that needs a long and exact travel. It can show the level behind it. |
| Meter | A level that is only shown: how loud, how much is taken away, how much of something is used. |
| Readout | A value that is only read, under its name. |
| Badge | A word or a count on a thing: the state it is in, or how many it holds. |
| Progress | That a task is under way: a bar when it is known how far it is or the task has a name, a spinner when there is only room to say it is busy. |
| Empty state | What a place says when it holds nothing, and the one thing to do about it. |
| Text field | One line of typed text. |
| Text area | Several lines of typed text, like a note. |
| Number field | A number that has to be exact: typed, stepped, or changed by dragging its name. |
| Select | One of a short list of options that need not all be in view. |
| Combobox | One of a long list of options, found by typing. |
| Checkbox | A setting that is on or off, among others that can be on together. |
| Switch | A setting that is on or off and takes effect at once. |
| Radio group | One of a few options that are written out, one under the other. |
| Tabs | Views of the same place, one in view at a time. |
| Toolbar | Controls that act on the same thing, in one row. |
| Card | A part of the page with a name of its own: one device, or one group of settings. |
| Collapsible | A part of a card or a page that folds away under its name, for what is not needed all the time. |
| Split | Parts of a window side by side, with the gap between them dragged to give one of them more room. |
| Layout | Rows and stacks that keep what they hold the right distance apart, and the line between two parts. |
| Text | Words on their own, in one of the named text styles. |
| List | Rows of things. Either one of them is chosen, or each one is pressed. |
| Tree | A list whose rows hold rows, like folders. |
| Scroll area | A window on something that is too long to show whole. |
| Menu | The actions on a thing, behind a button or a right click. |
| Menubar | Every menu of an app in one row, at the top of its window. |
| Popover | A few controls that hang from the button that opened them. |
| Tooltip | The name of a control that shows only an icon, with its shortcut. |
| Dialog | A question or a short task that takes the page over until it is answered. |
| Toast | A few words on what just happened, that go away again. |
| Command palette | Every command of the app in one list, found by typing. |

How the components are made and used on each platform:

- Web, with React: `references/web.md`
