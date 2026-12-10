import { View } from "nsh";
import { EnergyFlow } from "ely/home";
import { sample } from "../samples/home";

/** 1558 EnergyFlow: where power flows now: solar, the grid and the battery into the home and the car, with the grid import and export below. */
export function Demo() {
  return (
    <View class="gap-6">
      <EnergyFlow links={sample.flow_links} values={sample.grid_values} />
      <EnergyFlow links={sample.flow_links} values={sample.grid_values} variant="ruled" />
    </View>
  );
}
