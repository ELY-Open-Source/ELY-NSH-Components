import { View } from "nsh";
import { VehicleInspection } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0794 VehicleInspection: the walk-round check of a vehicle: each part marked pass or defect, the defects counted and called out, notes, submitted with a key. */
export function Demo() {
  return (
    <View class="gap-6">
      <VehicleInspection parts={sample.inspection_parts} />
      <VehicleInspection parts={sample.inspection_parts} variant="solid" />
    </View>
  );
}
