import { View } from "nsh";
import { LineChart } from "ely-nsh";

const categories = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const series = [
  { name: "This week", values: [1820, 2140, 1960, 2480, 2710, 3320, 2990] },
  { name: "Last week", values: [1640, 2000, 2080, 2210, 2390, 2860, 2540] },
];

export default function LineChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <LineChart label="Plays per day" categories={categories} series={series} />
    </View>
  );
}
