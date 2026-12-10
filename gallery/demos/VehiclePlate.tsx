import { View } from "nsh";
import { VehiclePlate } from "ely/travel";
import { sample } from "../samples/travel";

/** 1737 VehiclePlate: the number plate to look for, set large on a plate, with the car's make, colour and a lamp that blinks when it is near. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehiclePlate plate={sample.driver_plate} car={sample.driver_car} checked />
      <VehiclePlate plate={sample.driver_plate} car={sample.driver_car} variant="plate" />
    </View>
  );
}
