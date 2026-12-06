import { View } from "nsh";
import { BarChart } from "ely-nsh";

const categories = ["Kick", "Snare", "Bass", "Lead", "Vocals"];
const series = [
  { name: "Session A", values: [6, 9, 4, 12, 17] },
  { name: "Session B", values: [4, 7, 5, 8, 11] },
];

export default function BarChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <BarChart label="Takes per instrument" categories={categories} series={series} />
    </View>
  );
}
