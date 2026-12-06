import { View } from "nsh";
import { GaugeChart } from "ely-nsh";

export default function GaugeChartDemo() {
  return (
    <View>
      <GaugeChart label="Master level" value={-9} min={-60} max={0} />
    </View>
  );
}
