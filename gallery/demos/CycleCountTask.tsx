import { View } from "nsh";
import { CycleCountTask } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0732 CycleCountTask: a blind count of one bin: the bin and item, the count entered without the system's figure, then the variance and a reason once submitted. */
export function Demo() {
  return (
    <View class="gap-6">
      <CycleCountTask bin={sample.bins[0][2]} sku={sample.skus[0]} system={12} />
      <CycleCountTask bin={sample.bins[1][0]} sku={sample.skus[1]} system={40} variant="stepper" />
    </View>
  );
}
