import { useState } from "react";
import { Button, Card, Divider, Readout, Row, SegmentedControl, Select, Switch } from "../../system/web";

const devices = [
  { value: "speakers", label: "MacBook Pro Speakers" },
  { value: "headphones", label: "External Headphones" },
  { value: "interface", label: "Scarlett 2i2 USB" },
  { value: "display", label: "Studio Display Speakers" },
] as const;

const rates = ["44100", "48000", "96000"] as const;
const buffers = ["64", "128", "256", "512", "1024", "2048"] as const;

type Settings = {
  device: (typeof devices)[number]["value"];
  rate: (typeof rates)[number];
  buffer: (typeof buffers)[number];
  background: boolean;
  exclusive: boolean;
};

const initial: Settings = { device: "speakers", rate: "48000", buffer: "256", background: true, exclusive: false };

const kilohertz = (rate: Settings["rate"]) => `${Number(rate) / 1000} kHz`;

const same = (a: Settings, b: Settings) => a.device === b.device && a.rate === b.rate && a.buffer === b.buffer && a.background === b.background && a.exclusive === b.exclusive;

export default function AudioSettings() {
  const [applied, setApplied] = useState(initial);
  const [draft, setDraft] = useState(initial);
  const set =
    <Key extends keyof Settings>(key: Key) =>
    (value: Settings[Key]) =>
      setDraft((settings) => ({ ...settings, [key]: value }));
  const unchanged = same(draft, applied);
  const latency = (Number(draft.buffer) / Number(draft.rate)) * 1000;

  return (
    <Card
      title="Audio"
      description="Changes take effect when you apply them."
      footer={
        <>
          <Button disabled={unchanged} onClick={() => setDraft(applied)}>
            Revert
          </Button>
          <Button variant="primary" disabled={unchanged} onClick={() => setApplied(draft)}>
            Apply
          </Button>
        </>
      }
    >
      <Row equal align="start">
        <Select label="Output device" options={devices} value={draft.device} onValueChange={set("device")} />
        <SegmentedControl label="Sample rate" options={rates.map((value) => ({ value, label: kilohertz(value) }))} value={draft.rate} onValueChange={set("rate")} />
      </Row>
      <Row equal align="start">
        <Select label="Buffer size" options={buffers.map((value) => ({ value, label: `${value} samples` }))} value={draft.buffer} onValueChange={set("buffer")} />
        <Readout label="Latency" value={`${latency.toFixed(1)} ms`} note={`One buffer at ${kilohertz(draft.rate)}`} />
      </Row>
      <Divider />
      <Switch label="Keep audio running in the background" checked={draft.background} onCheckedChange={set("background")} />
      <Switch
        label="Exclusive mode"
        description="Gives this app sole use of the output device, for the lowest latency. Other apps stay silent while it is open."
        checked={draft.exclusive}
        onCheckedChange={set("exclusive")}
      />
    </Card>
  );
}
