import { View } from "nsh";
import { ChartTooltip } from "ely-nsh";

const items = [
  { name: "Drums", value: -9 },
  { name: "Bass", value: -14 },
  { name: "Lead", value: -12 },
];

export default function ChartTooltipDemo() {
  return (
    <View>
      <ChartTooltip title="Level by channel" items={items} />
    </View>
  );
}
