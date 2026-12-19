import { useState } from "react";
import { Card, Dialog, IconButton, Knob, type KnobProps, Menu, Meter, Readout, Row, SegmentedControl, TextField, Toggle, toast } from "../../system/web";

type Settings = { threshold: number; ratio: number; attack: number; release: number; makeup: number; detection: "peak" | "rms" };

const initial: Settings = { threshold: -18, ratio: 4, attack: 10, release: 120, makeup: 0, detection: "peak" };

type Dial = Pick<KnobProps, "label" | "unit" | "min" | "max" | "step"> & { name: Exclude<keyof Settings, "detection"> };

const dials = {
  level: [
    { name: "threshold", label: "Threshold", unit: "decibel", min: -60, max: 0, step: 0.1 },
    { name: "ratio", label: "Ratio", unit: "ratio", min: 1, max: 20, step: 0.1 },
  ],
  timing: [
    { name: "attack", label: "Attack", unit: "time", min: 0.1, max: 300, step: 0.1 },
    { name: "release", label: "Release", unit: "time", min: 10, max: 3000, step: 1 },
  ],
  output: [{ name: "makeup", label: "Makeup", unit: "decibel", min: 0, max: 24, step: 0.1 }],
} satisfies Record<string, readonly Dial[]>;

const standInInputLevel = { peak: -8, rms: -11 } satisfies Record<Settings["detection"], number>;

export default function Compressor() {
  const [settings, setSettings] = useState(initial);
  const [bypassed, setBypassed] = useState(false);
  const [removed, setRemoved] = useState(false);
  const [naming, setNaming] = useState(false);
  const [preset, setPreset] = useState("Compressor");

  if (removed) return null;

  const reduction = bypassed ? 0 : Math.min(0, (settings.threshold - standInInputLevel[settings.detection]) * (1 - 1 / settings.ratio));

  const copy = async () => {
    await navigator.clipboard.writeText(JSON.stringify(settings));
    toast("Settings copied");
  };

  const remove = () => {
    setRemoved(true);
    toast("Compressor removed", { action: { label: "Undo", onSelect: () => setRemoved(false) } });
  };

  return (
    <>
      <Card
        title="Compressor"
        action={
          <>
            <Toggle pressed={bypassed} onPressedChange={setBypassed}>
              Bypass
            </Toggle>
            <Menu
              align="end"
              trigger={<IconButton icon="more" label="More" />}
              items={[
                { label: "Save as preset…", icon: "save", onSelect: () => setNaming(true) },
                { label: "Copy settings", icon: "copy", onSelect: copy },
                { label: "Reset", icon: "refresh", onSelect: () => setSettings(initial) },
                { type: "separator" },
                { label: "Remove", icon: "trash", danger: true, onSelect: remove },
              ]}
            />
          </>
        }
      >
        <Row justify="between" align="start">
          {Object.entries(dials).map(([group, knobs]) => (
            <Row key={group}>
              {knobs.map((dial) => (
                <Knob
                  key={dial.name}
                  size="lg"
                  {...dial}
                  defaultValue={initial[dial.name]}
                  value={settings[dial.name]}
                  onValueChange={(value) => setSettings((now) => ({ ...now, [dial.name]: value }))}
                />
              ))}
            </Row>
          ))}
          <SegmentedControl
            label="Detection"
            options={[
              { value: "peak", label: "Peak" },
              { value: "rms", label: "RMS" },
            ]}
            value={settings.detection}
            onValueChange={(detection) => setSettings((now) => ({ ...now, detection }))}
          />
        </Row>
        <Row>
          <Readout label="Gain reduction" value={reduction} unit="decibel" />
          <Meter label="Gain reduction" kind="reduction" orientation="horizontal" levels={[reduction]} />
        </Row>
      </Card>
      <Dialog
        open={naming}
        onOpenChange={setNaming}
        title="Save as preset"
        actions={[{ label: "Cancel" }, { label: "Save", variant: "primary", onSelect: () => toast(`Preset “${preset.trim() || "Compressor"}” saved`) }]}
      >
        <TextField label="Name" value={preset} onChange={(event) => setPreset(event.target.value)} />
      </Dialog>
    </>
  );
}
