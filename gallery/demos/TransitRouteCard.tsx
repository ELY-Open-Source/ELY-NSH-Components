import { View } from "nsh";
import { TransitRouteCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1748 TransitRouteCard: one way to get there by transit: the leave and arrive times, the lines to ride as tags in order, the walk, the fare, and a key to take it. */
export function Demo() {
  return (
    <View class="gap-6">
      <TransitRouteCard times={sample.route_times} duration={sample.route_duration} lines={sample.route_lines} walk={sample.route_walk} fare={sample.route_fare} />
      <TransitRouteCard times={sample.route_times} duration={sample.route_duration} lines={sample.route_lines} walk={sample.route_walk} fare={sample.route_fare} variant="ink" />
    </View>
  );
}
