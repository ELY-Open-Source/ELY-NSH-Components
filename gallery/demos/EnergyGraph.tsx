import { View } from "nsh";
import { EnergyGraph } from "ely/car";
import { sample } from "../samples/car";

/** 1708 EnergyGraph: where the energy went, driving, climate and the rest stacked per day, over a day, week or month. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnergyGraph days={sample.energy_days} values={sample.energy_values} range={1} />
      <EnergyGraph days={sample.energy_days} values={sample.energy_values} range={1} variant="grouped" />
    </View>
  );
}
