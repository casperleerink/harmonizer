import { useState } from "react";
import { Badge, Card, Menubar, TextArea } from "../../system/web";

export default function SessionNotes() {
  const [text, setText] = useState("");
  /** The notes as they were last saved. */
  const [kept, setKept] = useState("");
  const changed = text !== kept;

  return (
    <Card title="Session notes" action={<Badge tone={changed ? "warning" : "success"}>{changed ? "Not saved" : "Saved"}</Badge>}>
      <Menubar
        label="Session notes"
        menus={[
          {
            label: "File",
            items: [
              { label: "Save", onSelect: () => setKept(text) },
              { label: "Revert", disabled: !changed, onSelect: () => setText(kept) },
            ],
          },
          { label: "Edit", items: [{ label: "Clear", danger: true, disabled: text === "", onSelect: () => setText("") }] },
        ]}
      />
      <TextArea label="Notes" placeholder="What happened in this session" value={text} onChange={(event) => setText(event.target.value)} />
    </Card>
  );
}
