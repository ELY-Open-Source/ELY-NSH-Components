import { signal, View } from "nsh";
import { Cascader } from "ely-nsh";

const SOUNDS = [
  { id: "drums", label: "Drums", children: [{ id: "kick", label: "Kick" }, { id: "snare", label: "Snare" }, { id: "hi-hat", label: "Hi-hat" }] },
  { id: "synths", label: "Synths", children: [{ id: "lead", label: "Lead" }, { id: "pad", label: "Pad" }, { id: "bass", label: "Bass" }] },
];

export default function CascaderDemo() {
  const v = signal("");
  return (
    <View class="w-full max-w-[480px] gap-9">
      <Cascader label="Sound" items={SOUNDS} value={v()} onChange={({ value }) => v.set(value)} />
    </View>
  );
}
