import { View } from "nsh";
import { RouteOverview } from "ely/car";
import { sample } from "../samples/car";

/** 1636 RouteOverview: the route before setting off: time, distance and arrival in a strip, the roads it takes in order, and a key to start. */
export function Demo() {
  return (
    <View class="gap-6">
      <RouteOverview figures={sample.route_figures} roads={sample.route_roads} lengths={sample.route_lengths} />
      <RouteOverview figures={sample.route_figures} roads={sample.route_roads} lengths={sample.route_lengths} variant="ledger" />
    </View>
  );
}
