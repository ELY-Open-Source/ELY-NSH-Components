import { View } from "nsh";
import { WavePlanningBoard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0729 WavePlanningBoard: picking waves planned on a bar chart of start and length, their orders on a board across the waves, the next wave released with a held key. */
export function Demo() {
  return (
    <View class="gap-6">
      <WavePlanningBoard waves={sample.waves} starts={[1, 3, 5]} hours={[2, 2, 3]} orders={sample.wave_orders} lanes={[0, 0, 1, 1, 2]} />
      <WavePlanningBoard waves={sample.waves} starts={[1, 3, 5]} hours={[2, 2, 3]} orders={sample.wave_orders} lanes={[0, 0, 1, 1, 2]} variant="lanes" />
    </View>
  );
}
