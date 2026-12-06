import { signal, View } from "nsh";
import { PropertyGrid } from "ely-nsh";

const start = [
  { name: "Name", kind: "text" as const, value: "Kick", options: [] },
  { name: "Gain", kind: "number" as const, value: "-6", options: [] },
  { name: "Pan", kind: "number" as const, value: "0", options: [] },
  { name: "Mute", kind: "toggle" as const, value: "false", options: [] },
  { name: "Output", kind: "choice" as const, value: "Main out", options: ["Main out", "Monitors", "Cue"] },
];

export default function PropertyGridDemo() {
  const items = signal(start);
  return (
    <View class="w-full max-w-[560px]">
      <PropertyGrid label="Track settings" items={items()}
        onChange={({ value }) => items.set(items().map((p) => (p.name === value.name ? { ...p, value: value.value } : p)))} />
    </View>
  );
}
