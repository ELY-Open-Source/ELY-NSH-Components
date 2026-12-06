import { View } from "nsh";
import { PieChart } from "ely-nsh";

const slices = [
  { name: "Drums", value: 34 },
  { name: "Bass", value: 22 },
  { name: "Synths", value: 26 },
  { name: "Vocals", value: 18 },
];

export default function PieChartDemo() {
  return (
    <View class="w-full max-w-[480px]">
      <PieChart label="Mix share by bus" slices={slices} />
    </View>
  );
}
