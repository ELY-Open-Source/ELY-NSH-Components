import { View } from "nsh";
import { FunnelChart } from "ely-nsh";

const steps = [
  { name: "Recorded", value: 120 },
  { name: "Edited", value: 84 },
  { name: "Mixed", value: 52 },
  { name: "Mastered", value: 31 },
  { name: "Released", value: 18 },
];

export default function FunnelChartDemo() {
  return (
    <View class="w-full max-w-[720px]">
      <FunnelChart label="Sessions to release" steps={steps} />
    </View>
  );
}
