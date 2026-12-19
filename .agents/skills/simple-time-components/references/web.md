# Components on the web

Drawn from the source by `bun run skills`. Change the source, not this file.

The components are React 19 components on [UI SDK](https://github.com/vercel-labs/ui), which gives them their behaviour and their accessibility. `system/core` holds every value and rule and knows nothing of React. `system/web` draws one stylesheet from it and holds the components.

## Setting a project up

1. Copy the `system` folder of this skill into the source of the project. It is the project's own code from then on.
2. Add what it is built on: `bun add @ui-sdk/core@0.1.0-beta.25 @ui-sdk/react@0.1.0-beta.25 react react-dom`.
3. Import `@ui-sdk/core/layer.css` before any other style, and load the font `Instrument Sans` in the weights 400, 500 and 600.
4. Put the app in one `<System>`, from `system/web`. It brings the styles and shows toasts and questions.

## Using a component

The props of a component are its types in its source file: they are the whole of what it can be told. It takes no `className` and no `style`. The rules it follows are the values and the comments in its core files.

| Component | Exports | Source | Rules | Examples |
|---|---|---|---|---|
| Button | `Button`, `IconButton` | `system/web/button.tsx` | `system/core/button.ts`, `system/core/control.ts`, `system/core/icons.ts` | `examples/web/compressor.tsx`, `examples/web/export-dialog.tsx`, `examples/web/settings.tsx`, `examples/web/start-screen.tsx`, `examples/web/transport.tsx`, `examples/web/voicing.tsx`, `examples/web/workspace.tsx` |
| Toggle | `Toggle`, `IconToggle` | `system/web/toggle.tsx` | `system/core/choice.ts`, `system/core/control.ts`, `system/core/icons.ts` | `examples/web/channel-strip.tsx`, `examples/web/compressor.tsx`, `examples/web/transport.tsx` |
| Segmented control | `SegmentedControl` | `system/web/segmented-control.tsx` | `system/core/control.ts`, `system/core/icons.ts`, `system/core/segmented.ts` | `examples/web/channel-strip.tsx`, `examples/web/compressor.tsx`, `examples/web/settings.tsx`, `examples/web/voicing.tsx` |
| Knob | `Knob` | `system/web/knob.tsx` | `system/core/knob.ts` | `examples/web/channel-strip.tsx`, `examples/web/compressor.tsx`, `examples/web/transport.tsx` |
| Fader | `Fader` | `system/web/fader.tsx` | `system/core/fader.ts` | `examples/web/channel-strip.tsx`, `examples/web/voicing.tsx` |
| Meter | `Meter` | `system/web/meter.tsx` | `system/core/meter.ts`, `system/core/value-control.ts`, `system/core/value.ts` | `examples/web/compressor.tsx`, `examples/web/start-screen.tsx` |
| Readout | `Readout`, `read` | `system/web/layout.tsx` | `system/core/layout.ts`, `system/core/readout.ts`, `system/core/value.ts`, `system/core/writing.ts` | `examples/web/compressor.tsx`, `examples/web/settings.tsx`, `examples/web/start-screen.tsx`, `examples/web/transport.tsx` |
| Badge | `Badge` | `system/web/badge.tsx` | `system/core/badge.ts` | `examples/web/session-notes.tsx` |
| Progress | `Progress`, `Spinner` | `system/web/progress.tsx` | `system/core/progress.ts` | `examples/web/workspace.tsx` |
| Empty state | `EmptyState` | `system/web/empty-state.tsx` | `system/core/empty.ts`, `system/core/icons.ts` | `examples/web/workspace.tsx` |
| Text field | `TextField` | `system/web/text-field.tsx` | `system/core/field.ts`, `system/core/icons.ts` | `examples/web/compressor.tsx`, `examples/web/export-dialog.tsx` |
| Text area | `TextArea` | `system/web/text-area.tsx` | `system/core/field.ts` | `examples/web/session-notes.tsx` |
| Number field | `NumberField` | `system/web/number-field.tsx` | `system/core/field.ts` | `examples/web/workspace.tsx` |
| Select | `Select` | `system/web/select.tsx` | `system/core/field.ts`, `system/core/icons.ts`, `system/core/menu.ts`, `system/core/panel.ts`, `system/core/select.ts` | `examples/web/channel-strip.tsx`, `examples/web/export-dialog.tsx`, `examples/web/settings.tsx` |
| Combobox | `Combobox` | `system/web/combobox.tsx` | `system/core/field.ts`, `system/core/menu.ts`, `system/core/panel.ts`, `system/core/select.ts` | `examples/web/browser.tsx` |
| Checkbox | `Checkbox` | `system/web/choice.tsx` | `system/core/choice.ts` | `examples/web/export-dialog.tsx` |
| Switch | `Switch` | `system/web/choice.tsx` | `system/core/choice.ts` | `examples/web/settings.tsx` |
| Radio group | `RadioGroup` | `system/web/choice.tsx` | `system/core/choice.ts` | `examples/web/export-dialog.tsx` |
| Tabs | `Tabs` | `system/web/tabs.tsx` | `system/core/icons.ts`, `system/core/tabs.ts` | `examples/web/browser.tsx` |
| Toolbar | `Toolbar`, `ToolbarSeparator` | `system/web/toolbar.tsx` | `system/core/control.ts`, `system/core/toolbar.ts` | `examples/web/channel-strip.tsx`, `examples/web/transport.tsx` |
| Card | `Card`, `Group` | `system/web/card.tsx` | `system/core/panel.ts` | `examples/web/browser.tsx`, `examples/web/channel-strip.tsx`, `examples/web/compressor.tsx`, `examples/web/session-notes.tsx`, `examples/web/settings.tsx`, `examples/web/start-screen.tsx`, `examples/web/transport.tsx`, `examples/web/voicing.tsx`, `examples/web/workspace.tsx` |
| Collapsible | `Collapsible` | `system/web/collapsible.tsx` | `system/core/collapsible.ts` | `examples/web/workspace.tsx` |
| Split | `Split` | `system/web/split.tsx` | `system/core/split.ts`, `system/core/value-control.ts` | `examples/web/workspace.tsx` |
| Layout | `Stack`, `Row`, `Grow`, `Divider` | `system/web/layout.tsx` | `system/core/layout.ts`, `system/core/readout.ts`, `system/core/value.ts`, `system/core/writing.ts` | `examples/web/channel-strip.tsx`, `examples/web/compressor.tsx`, `examples/web/export-dialog.tsx`, `examples/web/settings.tsx`, `examples/web/start-screen.tsx`, `examples/web/transport.tsx`, `examples/web/voicing.tsx`, `examples/web/workspace.tsx` |
| Text | `Text` | `system/web/layout.tsx` | `system/core/layout.ts`, `system/core/readout.ts`, `system/core/value.ts`, `system/core/writing.ts` | `examples/web/start-screen.tsx`, `examples/web/workspace.tsx` |
| List | `List` | `system/web/list.tsx` | `system/core/icons.ts`, `system/core/list.ts` | `examples/web/browser.tsx`, `examples/web/workspace.tsx` |
| Tree | `Tree` | `system/web/tree.tsx` | `system/core/tree.ts` | `examples/web/browser.tsx` |
| Scroll area | `ScrollArea` | `system/web/scroll-area.tsx` | `system/core/scroll.ts` | `examples/web/browser.tsx` |
| Menu | `Menu`, `ContextMenu` | `system/web/menu.tsx` | `system/core/icons.ts`, `system/core/menu.ts`, `system/core/panel.ts` | `examples/web/compressor.tsx`, `examples/web/transport.tsx` |
| Menubar | `Menubar` | `system/web/menu.tsx` | `system/core/icons.ts`, `system/core/menu.ts`, `system/core/panel.ts` | `examples/web/session-notes.tsx` |
| Popover | `Popover` | `system/web/popover.tsx` | `system/core/panel.ts`, `system/core/popover.ts` | `examples/web/transport.tsx` |
| Tooltip | `Tooltip` | `system/web/tooltip.tsx` | `system/core/panel.ts`, `system/core/tooltip.ts` | `examples/web/transport.tsx` |
| Dialog | `Dialog`, `confirm` | `system/web/dialog.tsx` | `system/core/button.ts`, `system/core/dialog.ts` | `examples/web/compressor.tsx`, `examples/web/export-dialog.tsx` |
| Toast | `toast` | `system/web/toast.tsx` | `system/core/toast.ts` | `examples/web/browser.tsx`, `examples/web/compressor.tsx`, `examples/web/export-dialog.tsx`, `examples/web/transport.tsx` |
| Command palette | `CommandPalette` | `system/web/command-palette.tsx` | `system/core/command.ts`, `system/core/icons.ts` | `examples/web/transport.tsx` |
