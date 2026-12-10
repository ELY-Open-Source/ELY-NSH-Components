import { View } from "nsh";
import { RouteOptimizer } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0763 RouteOptimizer: a route before and after optimising: the distance and time saved as figures with their trends, the new stop order with arrival times on a rail, applied with a working key. */
export function Demo() {
  return (
    <View class="gap-6">
      <RouteOptimizer stops={sample.route_stops} times={sample.route_times} saved={sample.route_saved} trend={sample.route_trend} />
      <RouteOptimizer stops={sample.route_stops} times={sample.route_times} saved={sample.route_saved} trend={sample.route_trend} variant="ink" />
    </View>
  );
}
