import { View } from "nsh";
import { OrderEntryPanel } from "ely/medical";
import { sample } from "../samples/medical";

/** 0860 OrderEntryPanel: entering orders: an order found by typing, the orders added so far as rows that can be dropped, a priority for the set, and a key to sign them. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderEntryPanel catalog={sample.order_catalog} />
      <OrderEntryPanel catalog={sample.order_catalog} variant="solid" />
    </View>
  );
}
