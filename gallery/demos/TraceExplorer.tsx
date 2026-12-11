import { View } from "nsh";
import { TraceExplorer } from "ely/ai";
import { sample } from "../samples/ai";

/** 2635 TraceExplorer: one trace: each span as a bar on a time line from when it started for how long, and the attributes of the span picked. */
export function Demo() {
  return (
    <View class="gap-6">
      <TraceExplorer spans={sample.trace_spans} starts={[1, 2, 5, 18, 20, 31]} durations={[42, 3, 12, 2, 10, 6]} attributes={sample.trace_attrs} />
      <TraceExplorer spans={sample.trace_spans} starts={[1, 2, 5, 18, 20, 31]} durations={[42, 3, 12, 2, 10, 6]} attributes={sample.trace_attrs} variant="ruled" />
    </View>
  );
}
