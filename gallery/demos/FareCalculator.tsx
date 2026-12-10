import { View } from "nsh";
import { FareCalculator } from "ely/travel";
import { sample } from "../samples/travel";

/** 1755 FareCalculator: what a trip costs: drums for the start and end zones, who is riding, and the fare worked out on a readout. */
export function Demo() {
  return (
    <View class="gap-6">
      <FareCalculator zones={sample.fare_zones} from={0} to={2} base={2.4} perZone={0.9} />
      <FareCalculator zones={sample.fare_zones} from={1} to={4} base={2.4} perZone={0.9} variant="flat" />
    </View>
  );
}
