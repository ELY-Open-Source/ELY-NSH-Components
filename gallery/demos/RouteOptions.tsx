import { View } from "nsh";
import { RouteOptions } from "ely/car";
import { sample } from "../samples/car";

/** 1637 RouteOptions: the routes to choose from as cards, each with its time and length, and what to avoid. */
export function Demo() {
  return (
    <View class="gap-6">
      <RouteOptions times={sample.route_times} value={0} avoid={[]} />
      <RouteOptions times={sample.route_times} value={2} avoid={sample.route_avoid} variant="accent" />
    </View>
  );
}
