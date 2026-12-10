import { View } from "nsh";
import { RideTypeSelector } from "ely/travel";
import { sample } from "../samples/travel";

/** 1731 RideTypeSelector: which ride to take: a card per ride type with its seats and price, a tag on the fastest, and a line on what the price covers. */
export function Demo() {
  return (
    <View class="gap-6">
      <RideTypeSelector types={sample.ride_types} seats={sample.ride_seats} prices={sample.ride_prices} value={1} />
      <RideTypeSelector types={sample.ride_types} seats={sample.ride_seats} prices={sample.ride_prices} variant="list" />
    </View>
  );
}
