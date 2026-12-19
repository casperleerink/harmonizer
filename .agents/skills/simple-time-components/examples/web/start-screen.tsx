import { Fragment, useState } from "react";
import { Button, Card, Divider, Grow, Meter, Readout, Row, read, Stack, Text } from "../../system/web";

const tempo = 120;
const signature = "4/4";
const load = 34;

const projects = [
  { name: "Night Drive", tempo: 124, signature: "4/4", edited: "2 hours ago" },
  { name: "Glass Harbor", tempo: 92, signature: "6/8", edited: "Yesterday" },
  { name: "Slow Bloom", tempo: 70, signature: "3/4", edited: "3 days ago" },
  { name: "Paper Lanterns", tempo: 140, signature: "4/4", edited: "Last week" },
  { name: "Untitled 12", tempo: 120, signature: "4/4", edited: "2 weeks ago" },
] as const;

const Start = () => {
  const [scanning, setScanning] = useState(false);
  return (
    <Stack>
      <Row equal align="stretch">
        <Card>
          <Row align="start">
            <Readout size="lg" label="Tempo" value={tempo} unit="tempo" />
            <Readout size="lg" label="Signature" value={signature} />
          </Row>
        </Card>
        <Card>
          <Readout size="lg" label="CPU load" value={load} unit="percent" />
          <Meter label="CPU load" kind="share" orientation="horizontal" levels={[load]} />
        </Card>
        <Card>
          <Readout size="lg" label="Free disk space" value="412 GB" note="of 1 TB" />
        </Card>
      </Row>
      <Card title="Recent projects">
        <Stack gap="sm">
          {projects.map((project, index) => (
            <Fragment key={project.name}>
              {index > 0 && <Divider />}
              <Row>
                <Grow>
                  <Stack gap="xs">
                    <Text>{project.name}</Text>
                    <Text kind="note">{`${read("tempo", project.tempo)} · ${project.signature}`}</Text>
                  </Stack>
                </Grow>
                <Text kind="note">{project.edited}</Text>
                <Button aria-label={`Open ${project.name}`}>Open</Button>
              </Row>
            </Fragment>
          ))}
        </Stack>
      </Card>
      <Card title="Plugins">
        <Row>
          <Grow>
            <Stack gap="xs">
              <Text>{scanning ? "Scanning your plugin folders…" : "No plugins found yet"}</Text>
              <Text kind="note">{scanning ? "Nothing found so far." : "Scan your plugin folders to use instruments and effects in your projects."}</Text>
            </Stack>
          </Grow>
          {scanning ? (
            <Button onClick={() => setScanning(false)}>Stop</Button>
          ) : (
            <Button variant="primary" leading="search" onClick={() => setScanning(true)}>
              Scan for plugins
            </Button>
          )}
        </Row>
      </Card>
    </Stack>
  );
};

export default Start;
