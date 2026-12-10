import { View } from "nsh";
import { VehicleAlerts } from "ely/car";
import { sample } from "../samples/car";

/** 1728 VehicleAlerts: the car's alerts behind a lamp key counting the unread ones, a list of each with its detail and time, to mark read or clear. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehicleAlerts items={sample.alerts} />
      <VehicleAlerts items={sample.alerts} variant="inline" />
    </View>
  );
}
