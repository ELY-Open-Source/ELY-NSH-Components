import { View } from "nsh";
import { RegressionAlert } from "ely/ai";
import { sample } from "../samples/ai";

/** 2593 RegressionAlert: a score that fell: the suite and the drop, the score across runs against the baseline, and keys to open the run or mute the alert. */
export function Demo() {
  return (
    <View class="gap-6">
      <RegressionAlert suite={sample.reg_suite} drop={sample.reg_drop} ticks={sample.reg_ticks} scores={[0.83, 0.84, 0.82, 0.71]} baseline={0.82} />
      <RegressionAlert suite={sample.reg_suite} drop={sample.reg_drop} ticks={sample.reg_ticks} scores={[0.83, 0.84, 0.82, 0.71]} baseline={0.82} variant="area" />
    </View>
  );
}
