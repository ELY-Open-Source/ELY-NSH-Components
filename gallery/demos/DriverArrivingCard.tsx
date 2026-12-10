import { View } from "nsh";
import { DriverArrivingCard } from "ely/travel";
import { sample } from "../samples/travel";

/** 1735 DriverArrivingCard: the driver on the way: a countdown to the pickup, the driver and car in a line, and keys to message or call. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriverArrivingCard arrives={sample.driver_arrives} driver={sample.driver_name} car={sample.driver_car} plate={sample.driver_plate} />
      <DriverArrivingCard arrives={sample.driver_arrives} driver={sample.driver_name} car={sample.driver_car} plate={sample.driver_plate} variant="inline" />
    </View>
  );
}
