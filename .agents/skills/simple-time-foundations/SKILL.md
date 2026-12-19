---
name: simple-time-foundations
description: "The colours, font, text styles, spacing, corners and control sizes of the Simple Time design system, and what each one is for. Use before choosing a colour, a text size or a distance for anything that carries the Simple Time brand: a screen, a page, a picture."
---

# Foundations

Drawn from the source by `bun run skills`. Change the source, not this file.

These are all the values there are. A design takes one of them and never a value of its own. When none fits, the system gets a new value, with what it is for, in `system/core` (see the `simple-time-components` skill).

How the values are written on each platform:

- Web: `references/web.md`

## Colour

Dark grounds, one bright ink, and colour only where it says something: how loud a sound is, and danger.

| Name | Value | Family | For |
|---|---|---|---|
| `frame` | #121317 | Grounds | The page itself, behind everything. |
| `surface` | #1B1D23 | Grounds | A panel on the page: a card, a menu, a dialog. |
| `well` | #0E0F12 | Grounds | What is sunk in: a field, a switch that is off. Also the shadow under a float. |
| `raised` | #2A2D35 | Grounds | What stands up to be pressed or dragged: a button, a grip, the chosen segment. |
| `ink` | #F4F5F7 | Ink | The one bright thing: the main button, the line of a value, what is on. |
| `onInk` | #121317 | Ink | Text and icons on ink. |
| `text` | #E9EBEF | Text | What is read. |
| `textSecondary` | #989CA8 | Text | What names or explains: captions, descriptions, what is not chosen. |
| `textMuted` | #838793 | Text | The quietest text that is still readable: a hint under a field. |
| `border` | #FFFFFF17 | Lines | A line between parts, and the empty part of a track. |
| `sound` | #7EE0A0 | Signals | A level that is safe, and a thing that went well. |
| `hot` | #F3D27A | Signals | A level that is close to too loud, and a warning. |
| `danger` | #F7657A | Signals | Too loud, wrong, or not to be undone. |

Contrast of text: `text` 15.6 on frame, 14.1 on surface; `textSecondary` 6.8 on frame, 6.1 on surface; `textMuted` 5.2 on frame, 4.7 on surface.

## Font

One family, Instrument Sans, in three weights. Figures all take the same width, so a value does not shake while it changes.

Family: `Instrument Sans`, then `system-ui, sans-serif`.

| Weight | Value | For |
|---|---|---|
| `regular` | 400 | Text that is read. |
| `medium` | 500 | Names, values and everything on a control. |
| `semibold` | 600 | Titles and big figures. |

## Text sizes

The sizes text can have, as size over line height. A product writes in the named styles below, not in a size.

| Name | Size | Line | Letter spacing | Styles that use it |
|---|---|---|---|---|
| `xs` | 12 | 16 | 0 | caption, value, note |
| `sm` | 14 | 20 | 0 | heading, body, quiet |
| `base` | 16 | 24 | 0 | title |
| `lg` | 18 | 28 | 0 | none |
| `xl` | 20 | 28 | 0 | none |
| `2xl` | 24 | 32 | 0 | display |
| `3xl` | 30 | 36 | -2% | none |
| `4xl` | 36 | 40 | -2% | none |
| `5xl` | 48 | 52 | -3% | none |
| `6xl` | 60 | 64 | -3% | none |

## Text styles

Every text is one of these, or one of these in another colour.

| Style | Size | Weight | Colour | For |
|---|---|---|---|---|
| `display` | 2xl | semibold | text | One big figure that a card is about. |
| `title` | base | semibold | text | The name of a dialog or a page. |
| `heading` | sm | medium | text | The name of a part: a card, a popover, a toast. |
| `body` | sm | regular | text | What there is to read. |
| `quiet` | sm | regular | textSecondary | Body text that only explains. |
| `caption` | xs | medium | textSecondary | The name of a value or a control. |
| `value` | xs | medium | text | A value that is read: small and bright. |
| `note` | xs | regular | textSecondary | Small print under something. |

## Space

Every distance is one of these, in points. 0, 2, 4, 6, 8, 10, 12, 14, 16, 24, 32.

How far apart things stand.

| Gap | Points | For |
|---|---|---|
| `xs` | 4 | Between the parts of one thing, like an icon and its name. |
| `sm` | 8 | Between things that act together, like the buttons of a row. |
| `md` | 16 | Between things that stand on their own, like fields or knobs. |
| `lg` | 24 | Between groups of them. |

How far a panel keeps what it holds from its edge.

| Panel | Points |
|---|---|
| Popover | 12 |
| Card | 16 |
| Dialog | 24 |

## Corners

What is pressed is a pill. A box is rounder the larger it is.

| Name | Points | For |
|---|---|---|
| `sm` | 6 | A small box inside something: a tab, a checkbox, a typed value. |
| `md` | 10 | A field. |
| `lg` | 14 | A panel: a card, a menu, a dialog. |
| `full` | pill | What is pressed or slid: a button, a segmented control, a switch, a track. |

## Controls

Every control comes in these heights.

| Size | Height | Text | Icon | For |
|---|---|---|---|---|
| `sm` | 24 | xs | 14 | In a toolbar or the head of a card. |
| `md` | 32 | sm | 16 | The usual size. |
| `lg` | 40 | sm | 16 | The one thing a page is about, and what a finger presses. |
