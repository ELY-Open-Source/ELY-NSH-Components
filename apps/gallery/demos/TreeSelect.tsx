import { signal, View } from "nsh";
import { TreeSelect } from "ely-nsh";

const FILES = [
  { id: "drums", label: "Drums", children: [{ id: "drums/kick.wav", label: "kick.wav" }, { id: "drums/snare.wav", label: "snare.wav" }, { id: "drums/hat.wav", label: "hat.wav" }] },
  { id: "synths", label: "Synths", children: [{ id: "synths/lead.wav", label: "lead.wav" }, { id: "synths/pad.wav", label: "pad.wav" }, { id: "synths/bass.wav", label: "bass.wav" }] },
];

export default function TreeSelectDemo() {
  const v = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <TreeSelect label="File" variant="path" items={FILES} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
