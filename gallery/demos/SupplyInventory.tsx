import { View } from "nsh";
import { SupplyInventory } from "ely/gov";
import { sample } from "../samples/gov";

/** 2462 SupplyInventory: relief supplies: the warehouse to show, each item's stock, need and gap in a ledger, and stock against need in bars. */
export function Demo() {
  return (
    <View class="gap-6">
      <SupplyInventory warehouses={sample.warehouses} warehouse={0} items={sample.supplies} stock={[8000, 1200, 300, 950, 60]} need={[12000, 1000, 450, 900, 120]} />
      <SupplyInventory warehouses={sample.warehouses} warehouse={1} items={sample.supplies} stock={[8000, 1200, 300, 950, 60]} need={[12000, 1000, 450, 900, 120]} variant="ledger" />
    </View>
  );
}
