import { signal, View } from "nsh";
import { Tree } from "ely-nsh";

const files = (folder: string, names: string[]) => names.map((n) => ({ id: `${folder}/${n}`, label: n }));
const items = [{
  id: "night-drive", label: "Night drive", children: [
    { id: "drums", label: "Drums", children: files("drums", ["Kick.wav", "Snare.wav"]) },
    { id: "synths", label: "Synths", children: files("synths", ["Lead.wav", "Pad.wav"]) },
    { id: "vocals", label: "Vocals", children: files("vocals", ["Lead vocal.wav"]) },
  ],
}];

export default function TreeDemo() {
  const value = signal("drums/Kick.wav");
  return (
    <View class="h-80 w-[320px] max-w-full">
      <Tree label="Project" items={items} value={value()} defaultExpanded={["night-drive", "drums"]}
        variant="mono" onChange={({ value: id }) => value.set(id)} />
    </View>
  );
}
