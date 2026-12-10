import { View } from "nsh";
import { PickupPin } from "ely/travel";
import { sample } from "../samples/travel";

/** 1729 PickupPin: where to be picked up: the nearby spots plotted around the rider, the chosen spot's address and walk, and a key to confirm it. */
export function Demo() {
  return (
    <View class="gap-6">
      <PickupPin points={sample.pickup_points} address={sample.pickup_address} walk={sample.pickup_walk} />
      <PickupPin points={sample.pickup_points} address={sample.pickup_address} walk={sample.pickup_walk} variant="sized" />
    </View>
  );
}
