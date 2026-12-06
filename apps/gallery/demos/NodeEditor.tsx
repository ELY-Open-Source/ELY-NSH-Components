import { signal, View } from "nsh";
import { NodeEditor } from "ely-nsh";

type Link = { from: string; output: number; to: string; input: number };

export default function NodeEditorDemo() {
  const nodes = signal([
    { id: "input", title: "Input", x: 0, y: 24, inputs: [], outputs: ["out"] },
    { id: "preamp", title: "Preamp", x: 200, y: 0, inputs: ["in"], outputs: ["out"] },
    { id: "compressor", title: "Compressor", x: 200, y: 160, inputs: ["in"], outputs: ["out"] },
    { id: "output", title: "Output", x: 400, y: 96, inputs: ["in"], outputs: [] },
  ]);
  const links = signal<Link[]>([
    { from: "input", output: 0, to: "preamp", input: 0 },
    { from: "preamp", output: 0, to: "compressor", input: 0 },
  ]);
  return (
    <View class="w-full max-w-[640px]">
      <NodeEditor
        label="Signal chain"
        nodes={nodes()}
        links={links()}
        onMove={({ id, x, y }) => nodes.set(nodes().map((n) => (n.id === id ? { ...n, x, y } : n)))}
        onConnect={({ value }) => links.set([...links().filter((l) => l.to !== value.to || l.input !== value.input), value])}
        onDisconnect={({ value }) => links.set(links().filter((l) => l.to !== value.to || l.input !== value.input))}
      />
    </View>
  );
}
