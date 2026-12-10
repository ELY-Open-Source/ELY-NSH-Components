import { View } from "nsh";
import { TrafficIncidents } from "ely/car";
import { sample } from "../samples/car";

/** 1641 TrafficIncidents: the incidents on the route: each road with what happened and the delay it adds. */
export function Demo() {
  return (
    <View class="gap-6">
      <TrafficIncidents roads={sample.incident_roads} kinds={[0, 2]} delays={[8, 4]} />
      <TrafficIncidents roads={[]} kinds={[]} delays={[]} variant="index" />
    </View>
  );
}
