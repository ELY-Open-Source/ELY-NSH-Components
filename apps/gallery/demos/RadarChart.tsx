import { View } from "nsh";
import { RadarChart } from "ely-nsh";

const axes = ["Sub", "Bass", "Low mid", "Mid", "High mid", "Air"];
const series = [
  { name: "Mix", values: [7, 8, 6, 7, 5, 4] },
  { name: "Reference", values: [6, 7, 7, 6, 6, 5] },
];

export default function RadarChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <RadarChart label="Mix balance" axes={axes} series={series} />
    </View>
  );
}
