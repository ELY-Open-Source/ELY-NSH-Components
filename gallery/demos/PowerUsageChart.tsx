import { View } from "nsh";
import { PowerUsageChart } from "ely/home";
import { sample } from "../samples/home";

/** 1559 PowerUsageChart: the home's power over a day, week or month, this period against the last. */
export function Demo() {
  return (
    <View class="gap-6">
      <PowerUsageChart values={sample.power_values} ticks={sample.power_ticks} range={0} />
      <PowerUsageChart values={sample.power_values} ticks={sample.power_ticks} range={0} variant="area" />
    </View>
  );
}
