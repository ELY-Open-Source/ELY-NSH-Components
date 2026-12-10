import { View } from "nsh";
import { DepthChart } from "ely/finance";
import { sample } from "../samples/finance";

/** 0366 DepthChart: cumulative bid and ask depth as two areas meeting at the mid price, the mid on a readout. */
export function Demo() {
  return (
    <View class="gap-6">
      <DepthChart bids={[42, 35, 27, 18, 12, 7, 3]} asks={[2, 6, 11, 19, 26, 33, 45]} ticks={sample.depth_ticks} mid={sample.mid} />
      <DepthChart bids={[42, 35, 27, 18, 12, 7, 3]} asks={[2, 6, 11, 19, 26, 33, 45]} ticks={sample.depth_ticks} mid={sample.mid} variant="line" />
    </View>
  );
}
