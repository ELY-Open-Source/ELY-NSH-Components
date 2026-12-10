import { View } from "nsh";
import { AnnotationMarker } from "ely/saas";
import { sample } from "../samples/saas";

/** 1082 AnnotationMarker: notes pinned to a chart: the trace, the notes on a timeline under it at their points, and a row to pin another note to a point. */
export function Demo() {
  return (
    <View class="gap-6">
      <AnnotationMarker series={sample.trend_series} values={sample.trend_values} ticks={sample.days} notes={sample.notes} at={sample.note_at} />
      <AnnotationMarker series={sample.trend_series} values={sample.trend_values} ticks={sample.days} notes={sample.notes} at={sample.note_at} variant="ledger" />
    </View>
  );
}
