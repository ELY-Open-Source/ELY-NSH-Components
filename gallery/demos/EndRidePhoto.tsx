import { View } from "nsh";
import { EndRidePhoto } from "ely/travel";
import { sample } from "../samples/travel";

/** 1772 EndRidePhoto: ending the ride with proof: a frame for the parked scooter's photo, the parking checks to tick, and an end key that wakes once both are done. */
export function Demo() {
  return (
    <View class="gap-6">
      <EndRidePhoto src={sample.parked_photo} checks={sample.parked_checks} />
      <EndRidePhoto variant="square" />
    </View>
  );
}
