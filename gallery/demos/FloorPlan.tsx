import { View } from "nsh";
import { FloorPlan } from "ely/home";
import { sample } from "../samples/home";

/** 1523 FloorPlan: the floor as a grid of cells shaded by temperature; a cell picked names its row and column below. */
export function Demo() {
  return (
    <View class="gap-6">
      <FloorPlan rows={sample.plan_rows} columns={sample.plan_columns} values={sample.plan_values} />
      <FloorPlan rows={sample.plan_rows} columns={sample.plan_columns} values={sample.plan_values} variant="dots" />
    </View>
  );
}
