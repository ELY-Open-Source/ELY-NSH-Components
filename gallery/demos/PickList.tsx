import { View } from "nsh";
import { PickList } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0727 PickList: the lines of a pick as ticks, each with its bin and count, how many are picked as a bar, and finished once all are ticked. */
export function Demo() {
  return (
    <View class="gap-6">
      <PickList skus={sample.skus} bins={sample.pick_bins} counts={sample.pick_counts} />
      <PickList skus={sample.skus} bins={sample.pick_bins} counts={sample.pick_counts} variant="card" />
    </View>
  );
}
