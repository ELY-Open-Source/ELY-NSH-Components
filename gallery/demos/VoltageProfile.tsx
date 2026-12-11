import { View } from "nsh";
import { VoltageProfile } from "ely/energy";
import { sample } from "../samples/energy";

/** 2304 VoltageProfile: bus voltages in per unit: a bar for each bus, and a table of the buses outside the band. */
export function Demo() {
  return (
    <View class="gap-6">
      <VoltageProfile buses={sample.buses} values={[1.012, 0.987, 0.941, 1.003, 1.058]} />
      <VoltageProfile buses={sample.buses} values={[1.002, 0.998, 0.991, 1.011, 1.024]} variant="striped" />
    </View>
  );
}
