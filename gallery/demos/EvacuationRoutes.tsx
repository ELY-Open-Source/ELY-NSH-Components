import { View } from "nsh";
import { EvacuationRoutes } from "ely/gov";
import { sample } from "../samples/gov";

/** 2455 EvacuationRoutes: choosing an evacuation route: each route with its walk time and whether it is open, and the chosen route's turns in order. */
export function Demo() {
  return (
    <View class="gap-6">
      <EvacuationRoutes routes={sample.routes} times={sample.route_times} states={[0, 1, 2]} turns={sample.route_turns} />
      <EvacuationRoutes routes={sample.routes} times={sample.route_times} states={[0, 1, 2]} turns={sample.route_turns} variant="card" />
    </View>
  );
}
