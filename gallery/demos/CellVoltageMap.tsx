import { View } from "nsh";
import { CellVoltageMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2338 CellVoltageMap: cell voltages: every cell by module in a grid, the highest, the lowest and the spread, a cell to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <CellVoltageMap modules={sample.modules} cells={sample.cell_numbers} volts={sample.cell_volts} />
      <CellVoltageMap modules={sample.modules} cells={sample.cell_numbers} volts={sample.cell_volts} variant="dots" />
    </View>
  );
}
