import { View } from "nsh";
import { InRideMap } from "ely/travel";
import { sample } from "../samples/travel";

/** 1738 InRideMap: the ride under way: the route drawn as a trace of distance left, the time and distance to go, and the next turn. */
export function Demo() {
  return (
    <View class="gap-6">
      <InRideMap left={sample.ride_left} figures={sample.ride_figures} turn={sample.ride_turn} />
      <InRideMap left={sample.ride_left} figures={sample.ride_figures} turn={sample.ride_turn} variant="area" />
    </View>
  );
}
