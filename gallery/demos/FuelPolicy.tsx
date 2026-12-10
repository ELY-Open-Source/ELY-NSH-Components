import { View } from "nsh";
import { FuelPolicy } from "ely/travel";
import { sample } from "../samples/travel";

/** 1779 FuelPolicy: the fuel rule for the rental: the policy, the level at pickup and the refuel fee, the level on a row of lamps, and a note on returning it full. */
export function Demo() {
  return (
    <View class="gap-6">
      <FuelPolicy details={sample.fuel_details} level={1} />
      <FuelPolicy details={sample.fuel_details} level={0.5} variant="cells" />
    </View>
  );
}
