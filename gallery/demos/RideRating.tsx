import { View } from "nsh";
import { RideRating } from "ely/travel";
import { sample } from "../samples/travel";

/** 1741 RideRating: rating the ride: five pads to light, chips for what went well, a note, and a key to send. */
export function Demo() {
  return (
    <View class="gap-6">
      <RideRating value={4} praise={sample.ride_praise} />
      <RideRating value={2} praise={[]} variant="bars" />
    </View>
  );
}
