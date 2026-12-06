import { host, type JSX, mount, signal, Text, View } from "nsh";
import { Button, Comparison, DiffViewer, GanttChart, JsonViewer, KpiStrip, LogViewer, StatCard } from "ely-nsh";

// Test-only probes: each control writes what it did as `<name>=<value>`; the launch parameter `only` mounts one, so Tab lands on it first.
const only = host.params.only ?? null;
const LONG = Array.from({ length: 1000 }, (_, i) => `line ${i + 1}`).join("\n");

function Fixture() {
  const got = signal("none");
  const lines = Array.from({ length: 1000 }, (_, i) => ({
    time: `00:${String(i).padStart(4, "0")}`,
    level: (i % 50 === 7 ? "error" : "info") as "error" | "info",
    message: `Probe line ${i}`,
  }));
  const probes: [string, () => JSX.Element][] = [
    ["StatCard", () => (
      <View>
        <StatCard label="Probe plays" value="1,204" delta="-12" />
        <StatCard label="Probe peak" value="-3.1 dB" variant="inline" />
        <StatCard label="Probe still" value="40" delta="0%" />
      </View>
    )],
    ["KpiStrip", () => (
      <KpiStrip label="Probe kpis" items={[
        { label: "Probe a", value: "12", delta: "+1" },
        { label: "Probe b", value: "48 kHz", delta: "" },
        { label: "Probe b", value: "96 kHz", delta: "" },
      ]} />
    )],
    ["ComparisonShort", () => (
      <Comparison label="Probe tiers" columns={["Probe free", "Probe pro"]} rows={[
        { feature: "Probe short row", cells: [{ included: true }] },
      ]} />
    )],
    ["Comparison", () => (
      <Comparison label="Probe tiers" columns={["Probe free", "Probe pro"]} variant="recommend" rows={[
        { feature: "Probe stems", cells: [{ included: false }, { included: true }] },
        { feature: "Probe tracks", cells: [{ included: true, value: "8" }, { included: true, value: "24" }] },
      ]} />
    )],
    ["DiffViewer", () => (
      <View style={{ height: 320, width: 640 }}>
        <DiffViewer label="Probe diff" oldValue={"a\nb\nc\n"} newValue={"a\nB\nc\nd\n"} />
      </View>
    )],
    ["DiffSplit", () => (
      <View style={{ height: 320, width: 720 }}>
        <DiffViewer label="Probe split" variant="split" oldValue={"abc\ndef\n"} newValue={"new\nabc\ndef\n"} />
      </View>
    )],
    ["DiffLong", () => (
      <View style={{ height: 420, width: 640 }}>
        <DiffViewer label="Probe long" oldValue={LONG} newValue={LONG} />
      </View>
    )],
    ["JsonScalar", () => (
      <View style={{ height: 200, width: 480 }}>
        <JsonViewer label="Probe scalar" source="1.2300" onSelect={({ value }) => got.set(`select [${value}]`)} />
      </View>
    )],
    ["GanttLong", () => (
      <View style={{ width: 720 }}>
        <GanttChart label="Probe long plan" size="small" days={1000} tasks={[{ name: "Probe year", start: 1, end: 1000 }]} />
      </View>
    )],
    ["JsonViewer", () => (
      <View style={{ height: 320, width: 480 }}>
        <JsonViewer label="Probe json" source={'{"tempo": 120, "tracks": [{"name": "Kick"}]}'}
          onSelect={({ value }) => got.set(`select ${value}`)} />
      </View>
    )],
    ["JsonLive", () => {
      const doc = signal('{"first": {"inner": 1}}');
      return (
        <View style={{ height: 320, width: 480 }}>
          <Button label="Probe next doc" onPress={() => doc.set('{"second": {"deep": 2}, "other": 3}')} />
          <JsonViewer label="Probe json" source={doc()} onSelect={({ value }) => got.set(`select ${value}`)} />
        </View>
      );
    }],
    ["JsonTwice", () => <JsonViewer label="Probe twice" source={'{"a": 1,\n "a": 2}'} />],
    ["JsonBroken", () => <JsonViewer label="Probe broken" source={'{\n  "a": ,\n}'} />],
    ["LogViewer", () => (
      <View style={{ height: 320, width: 640 }}>
        <LogViewer label="Probe log" lines={lines} />
      </View>
    )],
    ["LogLive", () => {
      const live = signal<typeof lines>([]);
      return (
        <View style={{ gap: 8 }}>
          <Button label="Probe fill" onPress={() => live.set(lines)} />
          <Button label="Probe clear" onPress={() => live.set([])} />
          <View style={{ height: 320, width: 640 }}>
            <LogViewer label="Probe log" lines={live()} />
          </View>
          <Button label="Probe after" onPress={() => got.set("after")} />
        </View>
      );
    }],
    ["GanttBad", () => (
      <View style={{ width: 720 }}>
        <GanttChart label="Probe plan" days={5} tasks={[{ name: "Probe late", start: 4, end: 9 }]} />
      </View>
    )],
    ["GanttChart", () => (
      <View style={{ width: 720 }}>
        <GanttChart label="Probe plan" today={4} tasks={[
          { name: "Probe track", start: 1, end: 2 },
          { name: "Probe mix", start: 3, end: 5 },
        ]} />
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
