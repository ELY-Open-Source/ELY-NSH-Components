import { View } from "nsh";
import { TreeTable } from "ely-nsh";

const columns = [
  { key: "item", title: "Item", width: 192 },
  { key: "length", title: "Length", width: 96, align: "end" as const },
];
const folders = ["Drums", "Synths", "Vocals"];
const tracks = ["Kick", "Snare", "Lead", "Pad", "Lead vocal", "Backing"];
const lengths = ["3:12", "3:12", "2:48", "3:40", "3:05", "2:56"];
const nodes = folders.flatMap((folder, f) => [
  { key: folder, depth: 0, cells: [folder, ""] },
  ...[0, 1].map((k) => ({ key: tracks[f * 2 + k], depth: 1, cells: [tracks[f * 2 + k], lengths[f * 2 + k]] })),
]);

export default function TreeTableDemo() {
  return (
    <View class="h-80 w-[320px] max-w-full">
      <TreeTable label="Project" columns={columns} nodes={nodes} variant="expanded" />
    </View>
  );
}
