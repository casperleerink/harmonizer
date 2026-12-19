import { Card, Fader, Grow, IconToggle, Knob, Row, SegmentedControl, Select, Stack, Toggle, Toolbar } from "../../system/web";

const level = { unit: "decibel", min: -60, max: 6, step: 0.1 } as const;

const inputs = [
  { value: "mic-1", label: "Mic 1" },
  { value: "mic-2", label: "Mic 2" },
  { value: "line-3-4", label: "Line 3/4" },
  { value: "none", label: "No input" },
] as const;

type Tap = "pre" | "post";

const taps = [
  { value: "pre", label: "Pre" },
  { value: "post", label: "Post" },
] as const satisfies readonly { value: Tap; label: string }[];

const sends: readonly { name: string; amount: number; on: boolean; tap: Tap }[] = [
  { name: "Reverb", amount: -12, on: true, tap: "post" },
  { name: "Delay", amount: -18, on: true, tap: "post" },
  { name: "Chorus", amount: -24, on: false, tap: "post" },
  { name: "Headphones", amount: -6, on: true, tap: "pre" },
];

const Channel = () => (
  <Row align="stretch">
    <Card title="Vocals" description="Channel 3">
      <Select label="Input" options={inputs} defaultValue="mic-1" />
      <Row align="end" justify="center">
        <Stack>
          <Knob label="Pan" unit="pan" min={-100} max={100} origin={0} defaultValue={0} />
          <Stack gap="sm">
            <Toggle>Mute</Toggle>
            <Toggle>Solo</Toggle>
            <Toggle>Arm</Toggle>
          </Stack>
        </Stack>
        <Fader label="Level" size="lg" {...level} defaultValue={0} levels={[-9.5, -12.2]} peaks={[-5.1, -6.8]} />
      </Row>
    </Card>
    <Grow>
      <Card title="Sends" description="From Vocals">
        <Stack gap="lg">
          {sends.map((send) => (
            <Row key={send.name} align="end">
              <Fader orientation="horizontal" label={send.name} {...level} defaultValue={send.amount} />
              <Toolbar label={`${send.name} send`} size="sm">
                <SegmentedControl label={`${send.name} tap`} options={taps} defaultValue={send.tap} />
                <IconToggle icon="power" label={`Send to ${send.name}`} variant="secondary" defaultPressed={send.on} />
              </Toolbar>
            </Row>
          ))}
        </Stack>
      </Card>
    </Grow>
  </Row>
);

export default Channel;
