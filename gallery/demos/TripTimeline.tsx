import { View } from "nsh";
import { TripTimeline } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0767 TripTimeline: one trip's stops as steps with planned and actual times, the distance driven on a bar, a stop picked to jump to it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TripTimeline stops={sample.route_stops} times={sample.trip_times} at={2} driven={0.46} />
      <TripTimeline stops={sample.route_stops} times={sample.trip_times} at={2} driven={0.46} variant="row" />
    </View>
  );
}
