import { View } from "nsh";
import { CostEstimate } from "ely/home";
import { sample } from "../samples/home";

/** 1574 CostEstimate: this month's energy bill so far and where it is heading, against last month, split by fuel. */
export function Demo() {
  return (
    <View class="gap-6">
      <CostEstimate value="£142" delta="+8%" trend={sample.cost_trend} parts={sample.cost_split} />
      <CostEstimate value="£96" delta="-5%" trend={sample.cost_trend} parts={sample.cost_split} variant="ink" />
    </View>
  );
}
