import { View } from "nsh";
import { MetricTileRow } from "ely/saas";
import { sample } from "../samples/saas";

/** 1067 MetricTileRow: a dashboard's headline figures in a row of tiles with their changes and traces, over a strip that picks the period they cover. */
export function Demo() {
  return (
    <View class="gap-6">
      <MetricTileRow labels={sample.metrics} values={sample.metric_values} deltas={sample.metric_deltas} trends={sample.metric_trends} />
      <MetricTileRow labels={sample.metrics} values={sample.metric_values} deltas={sample.metric_deltas} trends={sample.metric_trends} variant="ink" />
    </View>
  );
}
