import { View } from "nsh";
import { EnergyConsumption } from "ely/car";
import { sample } from "../samples/car";

/** 1633 EnergyConsumption: the energy used per 100 km over the last stretch: its average, best and worst in a strip over the trace. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnergyConsumption values={sample.use_values} ticks={sample.use_ticks} />
      <EnergyConsumption values={sample.use_values} ticks={sample.use_ticks} variant="area" />
    </View>
  );
}
