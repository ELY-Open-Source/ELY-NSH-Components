import { View } from "nsh";
import { DonutChart } from "ely-nsh";

const slices = [
  { name: "Audio", value: 412 },
  { name: "Stems", value: 268 },
  { name: "Samples", value: 154 },
  { name: "Projects", value: 46 },
];

export default function DonutChartDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <DonutChart label="Disk usage by kind" slices={slices} />
    </View>
  );
}
