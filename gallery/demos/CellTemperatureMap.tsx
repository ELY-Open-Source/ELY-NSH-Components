import { View } from "nsh";
import { CellTemperatureMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2339 CellTemperatureMap: cell temperatures: each module's sensors in a heat table with totals, and a lamp once any sensor runs hot. */
export function Demo() {
  return (
    <View class="gap-6">
      <CellTemperatureMap modules={sample.modules} sensors={sample.sensors} temperatures={sample.cell_temps} limit={45} />
      <CellTemperatureMap modules={sample.modules} sensors={sample.sensors} temperatures={sample.cell_temps} limit={30} variant="plain" />
    </View>
  );
}
