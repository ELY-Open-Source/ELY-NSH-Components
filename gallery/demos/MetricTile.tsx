import { View } from "nsh";
import { MetricTile } from "ely/saas";
import { sample } from "../samples/saas";

/** 1066 MetricTile: one figure on a dashboard: its reading, the change against the period before with a trace, and a key that pins how the figure is counted. */
export function Demo() {
  return (
    <View class="gap-6">
      <MetricTile label={sample.metrics[0]} value={sample.metric_values[0]} delta="+4.2%" period={sample.vs_last} trend={sample.trend} note={sample.metric_notes[0]} />
      <MetricTile label={sample.metrics[1]} value={sample.metric_values[1]} delta="-0.8%" period={sample.vs_last} trend={sample.trend} note={sample.metric_notes[1]} variant="ink" />
    </View>
  );
}
