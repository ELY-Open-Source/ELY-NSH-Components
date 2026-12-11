import { View } from "nsh";
import { NeighborCompare } from "ely/energy";
import { sample } from "../samples/energy";

/** 2393 NeighborCompare: against the neighbours: a lamp while this home uses more than average, its use against average and efficient homes, and use month by month. */
export function Demo() {
  return (
    <View class="gap-6">
      <NeighborCompare usage={sample.neighbor_use} lit={true} months={sample.months} history={sample.neighbor_history} />
      <NeighborCompare usage={sample.neighbor_use} months={sample.months} history={sample.neighbor_history} variant="stacked" />
    </View>
  );
}
