import { View } from "nsh";
import { MetricsExplorer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1197 MetricsExplorer: one metric at a time: a picker of metrics, a range switch, the metric's trace over the range, and its low, mean and high. */
export function Demo() {
  return (
    <View class="gap-6">
      <MetricsExplorer metrics={sample.metric_names} ticks={sample.metric_ticks} values={sample.metric_series} units={sample.metric_units} />
      <MetricsExplorer metrics={sample.metric_names} ticks={sample.metric_ticks} values={sample.metric_series} units={sample.metric_units} variant="area" />
    </View>
  );
}
