import { View } from "nsh";
import { ReorderPointCard } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0746 ReorderPointCard: when to reorder a SKU: stock on hand with its trend, a gauge with the reorder point marked against the maximum, the planning figures, and a reorder key that lights below the point. */
export function Demo() {
  return (
    <View class="gap-6">
      <ReorderPointCard sku={sample.skus[0]} stock={8} point={10} most={60} details={sample.reorder_details} trend={sample.stock_trend} />
      <ReorderPointCard sku={sample.skus[1]} stock={34} point={10} most={60} details={sample.reorder_details} trend={sample.stock_trend} variant="meter" />
    </View>
  );
}
