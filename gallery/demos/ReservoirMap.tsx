import { View } from "nsh";
import { ReservoirMap } from "ely/energy";
import { sample } from "../samples/energy";

/** 2396 ReservoirMap: the reservoir in plan: the property to show, its value across the grid, and a cell to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReservoirMap rows={sample.grid_rows} columns={sample.grid_columns} values={sample.reservoir_grid} />
      <ReservoirMap property={1} rows={sample.grid_rows} columns={sample.grid_columns} values={sample.reservoir_grid} variant="dots" />
    </View>
  );
}
