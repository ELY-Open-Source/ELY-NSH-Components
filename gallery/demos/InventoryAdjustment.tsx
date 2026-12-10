import { View } from "nsh";
import { InventoryAdjustment } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0749 InventoryAdjustment: correcting stock by hand: units added or taken off, the reason picked, a note, and the new on-hand shown before it is posted. */
export function Demo() {
  return (
    <View class="gap-6">
      <InventoryAdjustment sku={sample.skus[0]} stock={40} />
      <InventoryAdjustment sku={sample.skus[1]} stock={12} variant="card" />
    </View>
  );
}
