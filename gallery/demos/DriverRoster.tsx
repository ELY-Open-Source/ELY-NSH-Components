import { View } from "nsh";
import { DriverRoster } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0766 DriverRoster: the drivers on today's roster as faces with their status, and each one's shift, vehicle and hours left in a table that opens them. */
export function Demo() {
  return (
    <View class="gap-6">
      <DriverRoster names={sample.drivers} statuses={[0, 2, 2, 1, 3]} rows={sample.driver_rows} />
      <DriverRoster names={sample.drivers} statuses={[0, 2, 2, 1, 3]} rows={sample.driver_rows} variant="roster" />
    </View>
  );
}
