import { View } from "nsh";
import { TimeSeriesPanel } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1198 TimeSeriesPanel: a dashboard panel: a title with the latest reading, a legend that hides and shows series, a menu to edit, copy or remove the panel, and the traces. */
export function Demo() {
  return (
    <View class="gap-6">
      <TimeSeriesPanel title={sample.panel_title} series={sample.latency_series} ticks={sample.metric_ticks} values={sample.latency_values} unit="ms" />
      <TimeSeriesPanel title={sample.panel_title} series={sample.latency_series} ticks={sample.metric_ticks} values={sample.latency_values} unit="ms" variant="ink" />
    </View>
  );
}
