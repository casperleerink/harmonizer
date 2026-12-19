import { useState } from "react";
import { Button, Card, Divider, Fader, Group, type KnobProps, Row, SegmentedControl } from "../../system/web";

type Dial = Pick<KnobProps, "label" | "min" | "max" | "step" | "unit" | "origin"> & { name: string };

const hammer = [
  { name: "hardness", label: "Hardness", min: 0, max: 100, unit: "percent" },
  { name: "strike", label: "Strike point", min: 8, max: 20, unit: "percent" },
  { name: "noise", label: "Noise", min: -12, max: 12, step: 0.5, unit: "decibel", origin: 0 },
] as const satisfies readonly Dial[];

const strings = [
  { name: "unison", label: "Unison width", min: 0, max: 100, unit: "percent" },
  { name: "sympathetic", label: "Sympathetic", min: 0, max: 100, unit: "percent" },
  { name: "decay", label: "Decay", min: 500, max: 20000, step: 100, unit: "time" },
] as const satisfies readonly Dial[];

const body = [
  { name: "resonance", label: "Resonance", min: 0, max: 100, unit: "percent" },
  { name: "cutoff", label: "Cutoff", min: 1000, max: 16000, step: 100, unit: "hertz" },
] as const satisfies readonly Dial[];

const dials = [...hammer, ...strings, ...body];

const lids = [
  { value: "closed", label: "Closed" },
  { value: "half", label: "Half" },
  { value: "open", label: "Open" },
] as const;

const slots = [
  { value: "a", label: "A" },
  { value: "b", label: "B" },
] as const;

type Voicing = Record<(typeof dials)[number]["name"], number> & { lid: (typeof lids)[number]["value"] };
type Slot = (typeof slots)[number]["value"];

const factory: Voicing = { hardness: 55, strike: 12, noise: 0, unison: 20, sympathetic: 35, decay: 6000, resonance: 40, cutoff: 8000, lid: "half" };

export default function VoicingCard() {
  const [voicings, setVoicings] = useState<Record<Slot, Voicing>>({ a: factory, b: factory });
  const [slot, setSlot] = useState<Slot>("a");
  const voicing = voicings[slot];
  const changed = voicing.lid !== factory.lid || dials.some(({ name }) => voicing[name] !== factory[name]);

  const voice = (change: Partial<Voicing>) => setVoicings((all) => ({ ...all, [slot]: { ...all[slot], ...change } }));

  const fader = (dial: (typeof dials)[number]) => (
    <Fader key={dial.name} orientation="horizontal" {...dial} defaultValue={factory[dial.name]} value={voicing[dial.name]} onValueChange={(value) => voice({ [dial.name]: value })} />
  );

  return (
    <Card
      title="Voicing"
      action={
        <>
          <SegmentedControl label="Compare" options={slots} value={slot} onValueChange={setSlot} />
          <Button disabled={!changed} onClick={() => voice(factory)}>
            Reset
          </Button>
        </>
      }
    >
      <Row equal align="start">
        <Group title="Hammer">{hammer.map(fader)}</Group>
        <Divider />
        <Group title="Strings">{strings.map(fader)}</Group>
        <Divider />
        <Group title="Body">
          {body.map(fader)}
          <SegmentedControl label="Lid" options={lids} value={voicing.lid} onValueChange={(lid) => voice({ lid })} />
        </Group>
      </Row>
    </Card>
  );
}
