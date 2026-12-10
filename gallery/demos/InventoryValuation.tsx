import { View } from "nsh";
import { InventoryValuation } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0758 InventoryValuation: what the stock is worth under the costing method picked on a segment: the total big, each category's share as tiles, and the figures by category in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <InventoryValuation categories={sample.categories} values={sample.valuation} currency="EUR" />
      <InventoryValuation categories={sample.categories} values={sample.valuation} currency="EUR" variant="outline" />
    </View>
  );
}
