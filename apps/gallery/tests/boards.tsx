import { host, type JSX, mount, signal, Text, View } from "nsh";
import { Button, CardGrid, Feed, Kanban, Masonry, PropertyGrid, Timeline, Tree } from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one, so Tab lands on it first.
const only = host.params.only ?? null;

function Fixture() {
  const got = signal("none");
  const treeValue = signal("");
  const props = signal([
    { name: "Probe name", kind: "text" as const, value: "Kick", options: [] },
    { name: "Probe gain", kind: "number" as const, value: "-6", options: [] },
    { name: "Probe mute", kind: "toggle" as const, value: "false", options: [] },
    { name: "Probe out", kind: "choice" as const, value: "Main", options: ["Main", "Bus"] },
  ]);
  const posts = signal(Array.from({ length: 3 }, (_, i) => ({ author: `Probe ${i}`, time: `0${i}:00`, body: `Probe post ${i}` })));
  const columns = signal([
    { title: "Probe todo", cards: [{ id: "a", title: "Probe card a" }, { id: "b", title: "Probe card b" }] },
    { title: "Probe done", cards: [] as { id: string; title: string }[] },
  ]);
  const move = (card: string, column: number, index: number) => {
    const cols = columns().map((c) => ({ ...c, cards: c.cards.filter((k) => k.id !== card) }));
    const moved = columns().flatMap((c) => c.cards).find((k) => k.id === card)!;
    cols[column].cards.splice(index, 0, moved);
    columns.set(cols);
  };
  const lanes = signal([
    { title: "Probe left", cards: [{ id: "a", title: "Probe card a" }, { id: "b", title: "Probe card b" }] },
    { title: "Probe right ".repeat(60), cards: [{ id: "c", title: "Probe card c" }] },
  ]);
  const cards = [
    { title: "Probe pack a", value: "024", body: "Short" },
    { title: "Probe pack b", value: "", body: "A much longer body that wraps over several lines inside its card, so it stands tall" },
    { title: "Probe pack c", value: "", body: "Short" },
  ];
  const probes: [string, () => JSX.Element][] = [
    ["PropertyGrid", () => (
      <PropertyGrid label="Probe sheet" items={props()}
        onChange={({ value }) => { got.set(`change ${value.name} ${value.value}`); props.set(props().map((p) => p.name === value.name ? { ...p, value: value.value } : p)); }} />
    )],
    ["Tree", () => (
      <View style={{ height: 300, width: 360 }}>
        <Tree label="Probe tree" value={treeValue()} defaultExpanded={["f"]}
          items={[{ id: "f", label: "Probe folder", children: [{ id: "f/a", label: "Probe leaf a" }, { id: "f/b", label: "Probe leaf b" }] }]}
          onChange={({ value }) => { got.set(`change ${value}`); treeValue.set(value); }}
          onAction={({ value }) => got.set(`action ${value}`)} />
      </View>
    )],
    ["Timeline", () => (
      <Timeline label="Probe history" entries={[{ time: "21:00", title: "Probe record" }, { time: "21:04", title: "Probe bounce" }]} />
    )],
    ["Feed", () => (
      <View style={{ height: 480, width: 480 }}>
        <Feed label="Probe feed" posts={posts()} total={5}
          onLoadMore={() => { got.set(`more ${posts().length}`); const n = posts().length; if (n < 5) posts.set([...posts(), { author: `Probe ${n}`, time: "09:00", body: `Probe post ${n}` }]); }}
          onPress={({ value }) => got.set(`press ${value}`)} />
      </View>
    )],
    ["Kanban", () => (
      <View style={{ width: 720 }}>
        <Kanban label="Probe board" columns={columns()}
          onMove={({ value }) => { got.set(`move ${value.card} ${value.column} ${value.index}`); move(value.card, value.column, value.index); }}
          onPress={({ value }) => got.set(`press ${value}`)} />
      </View>
    )],
    ["KanbanTall", () => (
      <View style={{ width: 720 }}>
        <Kanban label="Probe tall" onMove={({ value }) => got.set(`move ${value.card} ${value.column} ${value.index}`)}
          columns={lanes()} />
        <Button label="Probe reverse" onPress={() => lanes.set([...lanes()].reverse())} />
      </View>
    )],
    ["CardGrid", () => <CardGrid label="Probe packs" items={cards} onPress={({ value }) => got.set(`press ${value}`)} />],
    ["Masonry", () => (
      <View style={{ width: 600 }}>
        <Masonry label="Probe notes" columns={2} items={cards} onPress={({ value }) => got.set(`press ${value}`)} />
      </View>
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
