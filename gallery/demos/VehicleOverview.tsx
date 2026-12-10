import { View } from "nsh";
import { VehicleOverview } from "ely/car";
import { sample } from "../samples/car";

/** 1710 VehicleOverview: the car at a glance in the app: its picture, the charge, range and odometer in a strip, and whether it is locked, cooled or guarded. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehicleOverview src={sample.car_picture} name={sample.car_name} figures={sample.car_figures} states={sample.car_states} updated={sample.car_updated} />
      <VehicleOverview src={sample.car_picture} name={sample.car_name} figures={sample.car_figures} states={sample.car_states} updated={sample.car_updated} variant="bleed" />
    </View>
  );
}
