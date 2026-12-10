import { View } from "nsh";
import { StockAgingChart } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0751 StockAgingChart: how long stock has sat: each warehouse's units split into age bands as bars, with the units past ninety days as a number. */
export function Demo() {
  return (
    <View class="gap-6">
      <StockAgingChart warehouses={sample.warehouses} bands={sample.age_bands} />
      <StockAgingChart warehouses={sample.warehouses} bands={sample.age_bands} variant="grouped" />
    </View>
  );
}
