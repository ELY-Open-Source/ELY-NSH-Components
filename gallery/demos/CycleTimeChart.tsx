import { View } from "nsh";
import { CycleTimeChart } from "ely/industry";
import { sample } from "../samples/industry";

/** 2227 CycleTimeChart: cycle times by station: each station's spread of cycle times as a box, the takt time on a readout, and how many stations run over it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CycleTimeChart stations={sample.stations} samples={[[52, 55, 54, 57, 53], [61, 63, 66, 60, 64], [48, 50, 47, 52, 49], [55, 57, 59, 56, 58]]} takt={58} />
      <CycleTimeChart stations={sample.stations} samples={[[50, 51, 53, 52, 54], [57, 58, 56, 59, 57], [44, 46, 45, 47, 48], [52, 55, 53, 54, 56]]} takt={58} variant="points" />
    </View>
  );
}
