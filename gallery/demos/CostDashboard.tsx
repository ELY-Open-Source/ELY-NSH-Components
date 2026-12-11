import { View } from "nsh";
import { CostDashboard } from "ely/ai";
import { sample } from "../samples/ai";

/** 2622 CostDashboard: what AI costs: spend this month with its change and trend, and the spend split by model in tiles. */
export function Demo() {
  return (
    <View class="gap-6">
      <CostDashboard spend="$4,210" delta="+12%" trend={[110, 126, 140, 133, 151, 162, 170]} models={sample.pg_models} costs={[3120, 1090]} />
      <CostDashboard spend="$3,760" delta="-4%" trend={[150, 140, 132, 128, 121, 119, 115]} models={sample.pg_models} costs={[2640, 1120]} variant="ink" />
    </View>
  );
}
