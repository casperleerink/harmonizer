import { useState } from "react";
import { Button, Card, CommandPalette, ContextMenu, IconButton, IconToggle, Knob, Popover, Row, read, Toggle, Toolbar, ToolbarSeparator, Tooltip, toast } from "../../system/web";

const usual = 120;

export default function Transport() {
  const [playing, setPlaying] = useState(false);
  const [tempo, setTempo] = useState(usual);
  const stop = () => setPlaying(false);

  return (
    <Card>
      <Row justify="between">
        <Toolbar label="Transport">
          <IconToggle icon="play" label="Play" shortcut="space" pressed={playing} onPressedChange={setPlaying} />
          <IconButton icon="stop" label="Stop" onClick={stop} />
          <IconButton icon="record" label="Record" shortcut="r" onClick={() => toast("Recording", { tone: "warning" })} />
          <ToolbarSeparator />
          <IconToggle icon="loop" label="Loop" shortcut="l" />
        </Toolbar>
        <Row gap="sm">
          <Tooltip label="Plays one bar before recording starts">
            <Toggle variant="ghost">Count in</Toggle>
          </Tooltip>
          <Popover title="Tempo" align="end" trigger={<Button trailing="down">{read("tempo", tempo)}</Button>}>
            <ContextMenu items={[{ label: "Reset", icon: "refresh", onSelect: () => setTempo(usual) }]}>
              <Knob size="lg" label="Tempo" unit="tempo" min={40} max={240} defaultValue={usual} value={tempo} onValueChange={setTempo} />
            </ContextMenu>
          </Popover>
          <CommandPalette
            label="Search commands"
            trigger={<IconButton icon="search" label="Commands" shortcut="mod+k" />}
            commands={[
              { label: playing ? "Stop" : "Play", icon: playing ? "stop" : "play", onSelect: () => setPlaying(!playing) },
              { label: "Reset tempo", icon: "refresh", keywords: ["bpm"], onSelect: () => setTempo(usual) },
              {
                type: "group",
                label: "Tempo",
                items: [90, 120, 140].map((beats) => ({ label: read("tempo", beats), onSelect: () => setTempo(beats) })),
              },
            ]}
          />
        </Row>
      </Row>
    </Card>
  );
}
