import { View } from "nsh";
import { ParkingZones } from "ely/travel";
import { sample } from "../samples/travel";

/** 1773 ParkingZones: where to leave a bike: each zone near the user by the hour as cells darker where more spaces are free, and a line on parking only inside a zone. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParkingZones zones={sample.bike_zones} hours={sample.bike_hours} values={sample.bike_free} />
      <ParkingZones zones={sample.bike_zones} hours={sample.bike_hours} values={sample.bike_free} variant="dots" />
    </View>
  );
}
