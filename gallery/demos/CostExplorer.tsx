import { View } from "nsh";
import { CostExplorer } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1247 CostExplorer: where cloud spend goes: a switch between periods, the total against the period before, spend per day stacked by service, and each service's share. */
export function Demo() {
  return (
    <View class="gap-6">
      <CostExplorer services={sample.cost_services} days={sample.cost_days} costs={sample.cost_values} previous={4120} currency="$" />
      <CostExplorer services={sample.cost_services} days={sample.cost_days} costs={sample.cost_values} previous={5200} currency="$" variant="grouped" />
    </View>
  );
}
