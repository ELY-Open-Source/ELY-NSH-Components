import { View } from "nsh";
import { AreaChart } from "ely-nsh";

const categories = ["Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const series = [{ name: "Hours", values: [412, 468, 431, 520, 588, 642] }];

export default function AreaChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <AreaChart label="Listening hours" categories={categories} series={series} />
    </View>
  );
}
