import { useEffect, useState } from "react";
import { Button, Card, Collapsible, EmptyState, List, NumberField, Progress, Row, Spinner, Split, Stack, Text } from "../../system/web";

const clips = [
  { value: "keys", label: "Keys, take 3", meta: "0:42" },
  { value: "room", label: "Room tone", meta: "1:10" },
  { value: "pedal", label: "Pedal noise", meta: "0:07" },
] as const;

export default function Workspace() {
  /** How much of the audio is imported, in percent. Nothing is imported until someone asks. */
  const [imported, setImported] = useState<number>();
  const [start, setStart] = useState<number | null>(1);

  useEffect(() => {
    if (imported === undefined || imported >= 100) return;
    const next = setTimeout(() => setImported(imported + 25), 300);
    return () => clearTimeout(next);
  }, [imported]);

  return (
    <div style={{ height: 320 }}>
      <Split
        panes={[
          {
            label: "clips",
            size: 40,
            min: 25,
            collapsible: true,
            content: (
              <Card title="Clips">
                {imported === undefined ? (
                  <EmptyState icon="note" title="No clips yet" description="Import audio and it is cut into clips." action={<Button onClick={() => setImported(0)}>Import audio</Button>} />
                ) : imported < 100 ? (
                  <Stack gap="sm">
                    <Progress label="Importing audio" value={imported} />
                    <Row gap="sm">
                      <Spinner size="sm" label="Cutting" />
                      <Text kind="note">Cutting at the silences</Text>
                    </Row>
                  </Stack>
                ) : (
                  <List label="Clips" rows={clips} defaultValue="keys" />
                )}
              </Card>
            ),
          },
          {
            label: "inspector",
            min: 30,
            content: (
              <Card title="Inspector">
                <Collapsible title="Clip" defaultOpen>
                  <Row equal align="start">
                    <NumberField label="Start" suffix="bars" min={1} max={64} value={start} onValueChange={setStart} error={start === null ? "A clip starts somewhere." : undefined} />
                    <NumberField label="Length" suffix="bars" min={1} max={64} defaultValue={4} />
                  </Row>
                </Collapsible>
                <Collapsible title="Fades">
                  <Row equal align="start">
                    <NumberField label="Fade in" suffix="ms" min={0} max={2000} step={5} defaultValue={10} />
                    <NumberField label="Fade out" suffix="ms" min={0} max={2000} step={5} defaultValue={40} />
                  </Row>
                </Collapsible>
              </Card>
            ),
          },
        ]}
      />
    </div>
  );
}
