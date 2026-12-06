import { View } from "nsh";
import { StackedBarChart } from "ely-nsh";

const categories = ["Low tide", "Static", "Afterglow", "Slow burn"];
const series = [
  { name: "Drums", values: [2.4, 1.8, 3.1, 2.2] },
  { name: "Synths", values: [1.2, 2.6, 1.9, 1.4] },
  { name: "Vocals", values: [0.8, 0.6, 1.3, 1.1] },
];

export default function StackedBarChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <StackedBarChart label="Storage per project" categories={categories} series={series} />
    </View>
  );
}
