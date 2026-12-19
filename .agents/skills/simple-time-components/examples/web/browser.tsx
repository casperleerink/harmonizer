import { useState } from "react";
import { Card, Combobox, List, ScrollArea, Tabs, Tree, toast } from "../../system/web";

const makers = [
  { value: "any", label: "Any maker" },
  { value: "simple-time", label: "Simple Time", keywords: ["factory"] },
  { value: "felt-works", label: "Felt Works" },
  { value: "north-room", label: "North Room", keywords: ["reverb"] },
  { value: "tape-and-wire", label: "Tape and Wire" },
] as const;

const presets = [
  { value: "felt", label: "Felt upright", description: "Soft and close", meta: "Piano" },
  { value: "hall", label: "Concert grand in a large hall", description: "Wide, with a long tail", meta: "Piano" },
  { value: "tape", label: "Worn tape", description: "Wow, flutter and hiss", meta: "Effect" },
  { value: "plate", label: "Bright plate", description: "Short and dense", meta: "Effect" },
  { value: "room", label: "Small room", description: "Dry, with early echoes", meta: "Space" },
  { value: "chamber", label: "Stone chamber", description: "Dark and slow", meta: "Space" },
] as const;

const library = [
  {
    value: "pianos",
    label: "Pianos",
    children: [
      { value: "upright", label: "Upright", meta: "12" },
      { value: "grand", label: "Grand", meta: "8" },
      { value: "prepared", label: "Prepared", children: [{ value: "bolts", label: "Bolts" }] },
    ],
  },
  { value: "effects", label: "Effects", children: [{ value: "wow", label: "Wow" }] },
] as const;

export default function Browser() {
  const [preset, setPreset] = useState<(typeof presets)[number]["value"]>("felt");
  const load = (name: string) => toast(`Loaded ${name}`);

  return (
    <Card title="Browser" description="Press Enter, or press twice, to load a sound.">
      <Combobox label="Maker" options={makers} defaultValue="any" />
      <Tabs
        label="Sounds"
        defaultValue="presets"
        tabs={[
          {
            value: "presets",
            label: "Presets",
            content: (
              <ScrollArea label="Presets" size="md">
                <List label="Presets" rows={presets} value={preset} onValueChange={setPreset} onOpen={load} />
              </ScrollArea>
            ),
          },
          { value: "library", label: "Library", content: <Tree label="Library" nodes={library} defaultExpanded={["pianos"]} onOpen={load} /> },
        ]}
      />
    </Card>
  );
}
