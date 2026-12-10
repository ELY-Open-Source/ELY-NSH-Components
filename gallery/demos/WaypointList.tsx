import { View } from "nsh";
import { WaypointList } from "ely/car";
import { sample } from "../samples/car";

/** 1643 WaypointList: the stops on the way, in order with the arrival at each, and a key to add one. */
export function Demo() {
  return (
    <View class="gap-6">
      <WaypointList stops={sample.stops} arrivals={sample.stop_times} />
      <WaypointList stops={sample.stops} arrivals={sample.stop_times} variant="index" />
    </View>
  );
}
