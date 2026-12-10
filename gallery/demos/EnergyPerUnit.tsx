import { View } from "nsh";
import { EnergyPerUnit } from "ely/industry";
import { sample } from "../samples/industry";

/** 2287 EnergyPerUnit: energy per unit made: this month's figure with its change and trend, and each line's figure against last month. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnergyPerUnit value="1.84 kWh" delta="-3.1%" trend={[2.02, 1.97, 1.95, 1.9, 1.84]} lines={sample.lines} values={sample.epu_values} />
      <EnergyPerUnit value="2.11 kWh" delta="+4.6%" trend={[1.98, 2.0, 2.03, 2.02, 2.11]} lines={sample.lines} values={sample.epu_values} variant="ink" />
    </View>
  );
}
