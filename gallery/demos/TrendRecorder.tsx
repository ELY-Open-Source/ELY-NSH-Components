import { View } from "nsh";
import { TrendRecorder } from "ely/industry";
import { sample } from "../samples/industry";

/** 2194 TrendRecorder: a trend recorder: tags over time as traces, a legend to hide some, and a key to hold the chart. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrendRecorder tags={sample.trend_tags} values={[[61, 62, 64, 63, 65, 66, 64], [48, 47, 49, 50, 52, 51, 50]]} ticks={sample.trend_ticks} unit="°C" />
      <TrendRecorder tags={sample.trend_tags} values={[[3.1, 3.4, 3.2, 3.6, 3.8, 3.5, 3.3], [2.0, 2.2, 2.1, 2.4, 2.6, 2.5, 2.3]]} ticks={sample.trend_ticks} unit="bar" variant="area" />
    </View>
  );
}
