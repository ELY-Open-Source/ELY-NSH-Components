import { View } from "nsh";
import { PickupScheduler } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0717 PickupScheduler: booking a courier to collect: the day on a calendar, a time window, instructions for the driver, booked with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PickupScheduler windows={sample.pickup_windows} />
      <PickupScheduler windows={sample.pickup_windows} variant="card" size="small" />
    </View>
  );
}
