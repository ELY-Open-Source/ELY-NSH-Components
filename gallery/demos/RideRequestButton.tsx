import { View } from "nsh";
import { RideRequestButton } from "ely/travel";
import { sample } from "../samples/travel";

/** 1733 RideRequestButton: the key that calls a ride, with the fare on it; it shows dots while the request goes out, beside a key to cancel. */
export function Demo() {
  return (
    <View class="gap-6">
      <RideRequestButton fare={sample.ride_fare} />
      <RideRequestButton fare={sample.ride_fare} loading variant="accent" />
    </View>
  );
}
