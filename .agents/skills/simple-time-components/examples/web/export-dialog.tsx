import { useState } from "react";
import { Button, Checkbox, confirm, Dialog, RadioGroup, Select, Stack, TextField, toast } from "../../system/web";

const formats = [
  { value: "wav", label: "WAV" },
  { value: "flac", label: "FLAC" },
  { value: "mp3", label: "MP3" },
] as const;

const depths = [
  { value: "16", label: "16 bit" },
  { value: "24", label: "24 bit" },
] as const;

const taken = ["Night Drive"];

export default function ExportDialog() {
  const [name, setName] = useState("Night Drive");
  const [format, setFormat] = useState<(typeof formats)[number]["value"]>("wav");
  const missing = name.trim() === "";

  /** A dialog stays open when its action fails, so a file is not replaced without a yes. */
  const write = async () => {
    if (missing) throw new Error("A file needs a name");
    const replaces = taken.includes(name.trim());
    if (replaces && !(await confirm({ title: `Replace “${name.trim()}”?`, description: "A file with this name is already there.", confirm: "Replace", danger: true })))
      throw new Error("Kept the file that was there");
    toast("Track exported", { tone: "success", description: `${name.trim()}.${format}` });
  };

  return (
    <Dialog
      trigger={<Button leading="save">Export…</Button>}
      title="Export track"
      description="Writes the track to one audio file."
      actions={[{ label: "Cancel" }, { label: "Export", variant: "primary", onSelect: write }]}
    >
      <Stack>
        <TextField label="Name" value={name} onChange={(event) => setName(event.target.value)} error={missing ? "A file needs a name." : undefined} />
        <Select label="Format" options={formats} value={format} onValueChange={setFormat} />
        <RadioGroup label="Bit depth" options={depths} defaultValue="24" />
        <Checkbox label="Include effects" defaultChecked />
      </Stack>
    </Dialog>
  );
}
