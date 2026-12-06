import { mount, signal, Storage, Text, View } from "nsh";
import { FindReplace, FormulaInput, NodeEditor, SlashMenu, SpreadsheetGrid, TerminalView, WhiteboardCanvas } from "ely-nsh";

// Test-only probes for the editors 2/2: each writes what it reports as `got=<value>`; storage `only` picks the case.
const only = await Storage.getItem("only");

function Fixture() {
  const got = signal("none");
  const formula = signal("");
  const slash = signal("");
  const notes = signal("kick snare kick");
  const nodes = signal([
    { id: "a", title: "Probe A", x: 0, y: 0, inputs: [], outputs: ["out"] },
    { id: "b", title: "Probe B", x: 240, y: 0, inputs: ["in"], outputs: [] },
  ]);
  const links = signal<{ from: string; output: number; to: string; input: number }[]>([]);
  const sheet = signal([{ track: "Kick", gain: "-6" }, { track: "Snare", gain: "-9" }]);
  const lines = signal([{ time: "00:00.0", level: "info" as const, message: "Probe ready" }]);
  const say = (what: string) => ({ value }: { value: unknown }) => got.set(`${what}:${typeof value === "string" ? value : JSON.stringify(value)}`);
  return (
    <View class="w-[640px] h-[860px] gap-2 p-6">
      {only === "FormulaInput" && <FormulaInput label="Probe formula" value={formula()} onChange={({ value }) => formula.set(value)} onSubmit={say("submit")} />}
      {only === "SlashMenu" && <SlashMenu label="Probe slash" value={slash()} options={["Heading", "List", "Quote"]}
        onChange={({ value }) => slash.set(value)} onMention={say("command")} />}
      {only === "FindReplace" && <FindReplace label="Probe find" text={notes()} onSelect={({ start, end }) => got.set(`select:${start},${end}`)}
        onReplace={({ value }) => { notes.set(value); got.set(`replace:${value}`); }} />}
      {only === "WhiteboardCanvas" && <WhiteboardCanvas label="Probe board" onChange={({ value }) => got.set(`strokes:${value.length}`)} />}
      {only === "WhiteboardDefault" && <WhiteboardCanvas />}
      {only === "NodeEditor" && <NodeEditor label="Probe graph" nodes={nodes()} links={links()}
        onMove={({ id, x, y }) => { nodes.set(nodes().map((n) => (n.id === id ? { ...n, x, y } : n))); got.set(`move:${id},${x},${y}`); }}
        onConnect={({ value }) => { links.set([...links(), value]); got.set(`connect:${value.from}.${value.output}>${value.to}.${value.input}`); }}
        onDisconnect={({ value }) => { links.set(links().filter((l) => l.to !== value.to || l.input !== value.input)); got.set(`disconnect:${value.from}>${value.to}`); }} />}
      {only === "SpreadsheetGrid" && (
        <View style={{ height: 240, width: 560 }}>
          <SpreadsheetGrid label="Probe sheet" columns={[{ key: "track", title: "Track" }, { key: "gain", title: "Gain" }]} data={sheet()}
            onCellChange={({ row, key, value }) => { sheet.set(sheet().map((r, i) => (i === row ? { ...r, [key]: value } : r))); got.set(`cell:${row},${key},${value}`); }} />
        </View>
      )}
      {only === "TerminalView" && (
        <View style={{ height: 240, width: 560 }}>
          <TerminalView label="Probe terminal" lines={lines()}
            onCommand={({ value }) => { lines.set([...lines(), { time: "00:00.1", level: "info", message: `$ ${value}` }]); got.set(`command:${value}`); }} />
        </View>
      )}
      <Text>{`got=${got()}`}</Text>
    </View>
  );
}

mount(Fixture);
