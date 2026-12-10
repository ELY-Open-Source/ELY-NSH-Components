import { View } from "nsh";
import { TraceWaterfall } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1201 TraceWaterfall: one request traced end to end: counts of spans and services with the total time, each span as a bar from its start, and the chosen span's service, start and duration. */
export function Demo() {
  return (
    <View class="gap-6">
      <TraceWaterfall spans={sample.spans} services={sample.span_services} starts={sample.span_starts} durations={sample.span_durations} />
      <TraceWaterfall spans={sample.spans} services={sample.span_services} starts={sample.span_starts} durations={sample.span_durations} variant="ruled" />
    </View>
  );
}
