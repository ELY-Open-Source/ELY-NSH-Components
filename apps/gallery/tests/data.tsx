import { host, type JSX, keymap, mount, signal, Text, View } from "nsh";
import { Button, DataTable, TextField, DescriptionList, EditableTable, List, PivotTable, TreeTable, VirtualList, VirtualTable } from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one, so Tab lands on it first.
const only = host.params.only ?? null;
const ROWS = 100_000;
let edits = 0;
const cols = [{ key: "name", title: "Probe name" }, { key: "n", title: "Probe n", align: "end" as const }];
const page = (start: number, n = 60) =>
  Array.from({ length: Math.max(0, Math.min(n, ROWS - start)) }, (_, k) => ({ name: `Probe row ${start + k}`, n: start + k }));
const items = (start: number, n = 60) =>
  Array.from({ length: Math.max(0, Math.min(n, ROWS - start)) }, (_, k) => ({ title: `Probe item ${start + k}`, value: `${start + k}` }));

function Fixture() {
  const editRows = signal([{ name: "Kick", n: 1 }, { name: "Snare", n: 2 }]);
  const got = signal("none"), held = signal(0), listHeld = signal(0);
  const table = (T: typeof DataTable) => (
    <View style={{ height: 320, width: 480 }}>
      <T label="Probe table" columns={cols} data={page(held())} dataStart={held()} rowCount={ROWS}
        onVisibleRowsChange={({ range: { start, end } }) => { got.set(`rows ${start}`); if (start < held() || end > held() + 60) held.set(Math.max(0, start - 10)); }}
        onRowPress={({ row }) => got.set(`row ${row}`)}
        onSelectionChange={({ selection }) => got.set(`select ${selection?.row ?? "none"}`)} />
    </View>
  );
  const list = (L: typeof List) => (
    <View style={{ height: 320, width: 480 }}>
      <L label="Probe list" items={items(listHeld())} dataStart={listHeld()} rowCount={ROWS}
        onVisibleRowsChange={({ range: { start, end } }) => { got.set(`rows ${start}`); if (start < listHeld() || end > listHeld() + 60) listHeld.set(Math.max(0, start - 10)); }}
        onPress={({ value }) => got.set(`press ${value}`)} />
    </View>
  );
  const probes: [string, () => JSX.Element][] = [
    ["DataTable", () => table(DataTable)],
    ["VirtualTable", () => table(VirtualTable)],
    ["EditableTable", () => (
      <View style={{ height: 200, width: 480 }}>
        <EditableTable label="Probe edit" columns={cols} data={editRows()}
          onCellChange={({ row, key, value }) => {
            got.set(`edit ${row} ${key} ${value} #${++edits}`);
            if (!value.includes("reject")) editRows.set(editRows().map((r, i) => (i === row ? { ...r, [key]: value } : r)));
          }} />
        <Button label="Probe bump" onPress={() => editRows.set(editRows().map((r, i) => (i === 1 ? { ...r, name: "Snare X" } : r)))} />
      </View>
    )],
    ["EditablePinned", () => (
      <View style={{ height: 200, width: 480 }}>
        <EditableTable label="Probe pinned" columns={[{ key: "name", title: "Probe name" }, { key: "gain", title: "Probe gain", fixed: true }]}
          data={[{ name: "Kick", gain: "-6" }]}
          onCellChange={({ row, key, value }) => got.set(`edit ${row} ${key} ${value} #${++edits}`)} />
      </View>
    )],
    ["EditableSame", () => {
      keymap.bind({ escape: () => got.set(`escape app #${++edits}`) }, { when: "always" });
      return (
        <View style={{ height: 360, width: 480 }}>
          <EditableTable label="Probe same" columns={cols} data={[{ name: "Same", n: 1 }, { name: "Same", n: 2 }]}
            onCellChange={({ row, key, value }) => got.set(`edit ${row} ${key} ${value} #${++edits}`)} />
          <TextField label="Probe outside" />
        </View>
      );
    }],
    ["TreeTable", () => (
      <View style={{ height: 240, width: 480 }}>
        <TreeTable label="Probe tree" columns={cols} onToggle={({ key, open }) => got.set(`toggle ${key} ${open}`)}
          nodes={[
            { key: "a", depth: 0, cells: ["Probe folder", "2"] },
            { key: "a1", depth: 1, cells: ["Probe leaf", "1"] },
            { key: "b", depth: 0, cells: ["Probe other", "0"] },
          ]} />
      </View>
    )],
    ["PivotTable", () => (
      <View style={{ height: 200, width: 480 }}>
        <PivotTable label="Probe pivot" rowTitle="Probe who"
          records={[{ row: "Bass", column: "Mon", value: 2 }, { row: "Keys", column: "Tue", value: 3 }, { row: "Bass", column: "Mon", value: 1 }]} />
      </View>
    )],
    ["List", () => list(List)],
    ["VirtualList", () => list(VirtualList)],
    ["ListPartial", () => (
      <View style={{ height: 320, width: 480 }}>
        <List label="Probe partial" items={[{ title: "Probe served", value: "10" }]} dataStart={10} rowCount={20}
          onPress={({ value }) => got.set(`press ${value}`)} />
      </View>
    )],
    ["DescriptionList", () => (
      <DescriptionList label="Probe props" items={[{ term: "Probe rate", value: "48000" }, { term: "Probe depth", value: "24" }]} />
    )],
  ];
  return (
    <View>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
      <Text>{`got=${got()}`}</Text>
    </View>
  );
}

mount(Fixture);
