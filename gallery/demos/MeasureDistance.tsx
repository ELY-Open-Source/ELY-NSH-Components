import { View } from "nsh";
import { MeasureDistance } from "ely/travel";
import { sample } from "../samples/travel";

/** 1819 MeasureDistance: measuring on the map: the points dropped in order, the distance and area they make, and keys to undo the last or clear. */
export function Demo() {
  return (
    <View class="gap-6">
      <MeasureDistance points={sample.measure_points} figures={sample.measure_figures} />
      <MeasureDistance points={sample.measure_points} figures={sample.measure_figures} variant="bracket" />
    </View>
  );
}
