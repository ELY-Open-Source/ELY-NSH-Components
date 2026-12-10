import { View } from "nsh";
import { InventoryTable } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0689 InventoryTable: stock by product as a ledger sheet that edits in place, a switch narrowing it to the lines at or under their reorder point. */
export function Demo() {
  return (
    <View class="gap-6">
      <InventoryTable rows={sample.stock} />
      <InventoryTable rows={sample.stock} variant="ledger" />
    </View>
  );
}
