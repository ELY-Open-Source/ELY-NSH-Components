import { View } from "nsh";
import { CostPerShipment } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0799 CostPerShipment: what a shipment costs: the average now and its change, and each month's cost split into linehaul, fuel, handling and accessorials as stacked bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <CostPerShipment months={sample.months} parts={sample.cost_parts} average={sample.cost_average} change="-3.1%" currency="EUR" />
      <CostPerShipment months={sample.months} parts={sample.cost_parts} average={sample.cost_average} change="+1.4%" currency="EUR" variant="grouped" />
    </View>
  );
}
