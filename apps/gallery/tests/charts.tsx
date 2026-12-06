import { type JSX, mount, signal, Storage, View } from "nsh";
import {
  AreaChart, BarChart, BoxPlot, BubbleChart, CandlestickChart, ChartLegend, ChartTooltip, DonutChart, FunnelChart, GaugeChart,
  Heatmap, Histogram, LineChart, PieChart, RadarChart, SankeyChart, ScatterChart, Sparkline, StackedBarChart, Treemap,
} from "ely-nsh";

// Test-only probes; storage `only` mounts one, so Tab lands on it first.
const only = await Storage.getItem("only");
const categories = ["Probe a", "Probe b"];
const series = [{ name: "Probe s", values: [3, 1820] }, { name: "Probe t", values: [-2, 4] }];

function LineLive() {
  const live = signal(series);
  setTimeout(() => live.set([{ name: "Probe s", values: [4, 1821] }, { name: "Probe t", values: [-1, 5] }]), 600);
  return <LineChart label="Probe line" categories={categories} series={live()} />;
}

function PieRename() {
  const live = signal([{ name: "Probe orig", value: 2 }, { name: "Probe y", value: 1 }]);
  setTimeout(() => live.set([{ name: "Probe renamed", value: 2 }, { name: "Probe y", value: 1 }]), 600);
  return <PieChart label="Probe pie" slices={live()} />;
}

function LineShrink() {
  const live = signal(["Probe c1", "Probe c2", "Probe c3"]);
  const values = signal([1, 2, 3]);
  setTimeout(() => { live.set(["Probe c1"]); values.set([1]); }, 1500);
  return <LineChart label="Probe line" categories={live()} series={[{ name: "Probe s", values: values() }]} />;
}

function LineEmpty() {
  const cats = signal(["Probe c1", "Probe c2", "Probe c3"]);
  const values = signal([1, 2, 3]);
  setTimeout(() => { cats.set([]); values.set([]); }, 1500);
  setTimeout(() => { cats.set(["Probe d", "Probe e", "Probe f"]); values.set([10, 20, 30]); }, 2500);
  return <LineChart label="Probe line" categories={cats()} series={[{ name: "Probe s", values: values() }]} />;
}

function PieGone() {
  const live = signal([{ name: "Probe first", value: 2 }, { name: "Probe y", value: 1 }]);
  setTimeout(() => live.set([{ name: "Probe first", value: 0 }, { name: "Probe y", value: 1 }]), 1500);
  return <PieChart label="Probe pie" slices={live()} />;
}

function Fixture() {
  const probes: [string, () => JSX.Element][] = [
    ["LineChart", () => <LineChart label="Probe line" categories={categories} series={series} />],
    ["LineBad", () => <LineChart label="Probe line" categories={categories} series={[{ name: "Probe s", values: [1] }]} />],
    ["AreaChart", () => <AreaChart label="Probe area" categories={categories} series={series} />],
    ["BarChart", () => <BarChart label="Probe bars" categories={categories} series={series} />],
    ["StackedBarChart", () => <StackedBarChart label="Probe stack" categories={categories} series={series} />],
    ["PieChart", () => <PieChart label="Probe pie" slices={[{ name: "Probe x", value: 3 }, { name: "Probe y", value: 1 }]} />],
    ["PieBad", () => <PieChart label="Probe pie" slices={[{ name: "Probe neg", value: -1 }]} />],
    ["DonutChart", () => <DonutChart label="Probe donut" slices={[{ name: "Probe x", value: 1000 }, { name: "Probe y", value: 204 }]} />],
    ["ScatterChart", () => <ScatterChart label="Probe scatter" xLabel="Probe tempo" yLabel="Probe loud" points={[{ x: 120, y: -8.5 }, { x: 90, y: -6 }]} />],
    ["ScatterBad", () => <ScatterChart label="Probe scatter" points={[{ x: Number.NaN, y: 1 }]} />],
    ["BubbleChart", () => <BubbleChart label="Probe bubbles" points={[{ x: 120, y: 4, size: 240 }, { x: 90, y: 3, size: 60 }]} />],
    ["Heatmap", () => <Heatmap label="Probe heat" rows={["Probe r1", "Probe r2"]} columns={["Probe c1", "Probe c2"]} values={[1, 2, 3, 4]} />],
    ["HeatBad", () => <Heatmap label="Probe heat" rows={["Probe r1", "Probe r2"]} columns={["Probe c1", "Probe c2"]} values={[1, 2, 3]} />],
    ["LineLive", () => <LineLive />],
    ["PieRename", () => <PieRename />],
    ["LineShrink", () => <LineShrink />],
    ["LineEmpty", () => <LineEmpty />],
    ["PieGone", () => <PieGone />],
    ["DonutHuge", () => <DonutChart label="Probe donut" slices={[{ name: "Probe x", value: 1e150 }, { name: "Probe y", value: 1e150 }]} />],
    ["DonutOver", () => <DonutChart label="Probe donut" slices={[{ name: "Probe x", value: 1e308 }, { name: "Probe y", value: 1e308 }]} />],
    ["HeatDup", () => <Heatmap label="Probe heat" rows={["Probe r", "Probe r"]} columns={["Probe c", "Probe c"]} values={[1, 2, 3, 4]} />],
    ["PieZero", () => <PieChart label="Probe pie" slices={[1, 0, 0, 1, 1].map((value, i) => ({ name: `Probe ${i}`, value }))} />],
    ["RadarChart", () => <RadarChart label="Probe radar" axes={["Probe sub", "Probe mid", "Probe air"]} series={[{ name: "Probe mix", values: [7, 5, 4] }]} />],
    ["BoxPlot", () => <BoxPlot label="Probe box" groups={[{ name: "Probe g", values: [1, 2, 3, 4, 5, 6, 7, 8, 100] }]} />],
    ["BoxBad", () => <BoxPlot label="Probe box" groups={[{ name: "Probe g", values: [] }]} />],
    ["CandlestickChart", () => <CandlestickChart label="Probe candles" candles={[{ date: "Probe d", open: 2, high: 3, low: 1, close: 2.5 }]} />],
    ["CandleBad", () => <CandlestickChart label="Probe candles" candles={[{ date: "Probe d", open: 2, high: 1.5, low: 1, close: 1.2 }]} />],
    ["Histogram", () => <Histogram label="Probe bins" values={[0, 1, 2, 3, 4, 10]} bins={5} />],
    ["HistBad", () => <Histogram label="Probe bins" values={[1, Number.NaN]} />],
    ["Treemap", () => <Treemap label="Probe tiles" items={[{ name: "Probe big", value: 3 }, { name: "Probe small", value: 1 }]} />],
    ["TreemapBad", () => <Treemap label="Probe tiles" items={[{ name: "Probe neg", value: -1 }]} />],
    ["SankeyChart", () => <SankeyChart label="Probe flows" nodes={["Probe in", "Probe bus", "Probe out"]} flows={[{ from: 0, to: 1, value: 3 }, { from: 1, to: 2, value: 3 }]} />],
    ["SankeyLoop", () => <SankeyChart label="Probe flows" nodes={["Probe a", "Probe b"]} flows={[{ from: 0, to: 1, value: 1 }, { from: 1, to: 0, value: 1 }]} />],
    ["FunnelChart", () => <FunnelChart label="Probe funnel" steps={[{ name: "Probe top", value: 200 }, { name: "Probe end", value: 50 }]} />],
    ["GaugeChart", () => <GaugeChart label="Probe gauge" value={25} />],
    ["GaugeBad", () => <GaugeChart label="Probe gauge" value={120} />],
    ["Sparkline", () => <Sparkline label="Probe spark" values={[3, 1, 5, 4]} />],
    ["ChartTooltip", () => <ChartTooltip title="Probe tue" items={[{ name: "Probe drums", value: 4 }, { name: "Probe bass", value: 2.5 }]} />],
  ];
  return (
    <View style={{ width: 720 }}>
      {probes.filter(([n]) => only === null || only === n).map(([, make]) => make())}
    </View>
  );
}

mount(Fixture);
