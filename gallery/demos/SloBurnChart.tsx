import { View } from "nsh";
import { SloBurnChart } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1211 SloBurnChart: how fast an objective spends its error budget: the budget left on a meter, the burn rate against the target, a warning while it burns too fast, and the budget left day by day. */
export function Demo() {
  return (
    <View class="gap-6">
      <SloBurnChart days={sample.days} remaining={sample.budget_left} target={99.9} burn={0.8} />
      <SloBurnChart days={sample.days} remaining={sample.budget_left} target={99.9} burn={2.4} variant="area" />
    </View>
  );
}
