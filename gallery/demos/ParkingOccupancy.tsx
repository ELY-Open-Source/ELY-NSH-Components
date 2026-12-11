import { View } from "nsh";
import { ParkingOccupancy } from "ely/gov";
import { sample } from "../samples/gov";

/** 2476 ParkingOccupancy: parking across the city: how full all lots are on a ring, the free spaces in big digits, and each lot with its free spaces. */
export function Demo() {
  return (
    <View class="gap-6">
      <ParkingOccupancy lots={sample.car_parks} free={[42, 0, 118, 9, 230]} total={[300, 120, 400, 80, 650]} />
      <ParkingOccupancy lots={sample.car_parks} free={[42, 0, 118, 9, 230]} total={[300, 120, 400, 80, 650]} variant="segments" />
    </View>
  );
}
