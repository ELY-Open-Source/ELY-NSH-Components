import { View } from "nsh";
import { OrderList } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0646 OrderList: past orders as a table narrowed by status tabs, each row its number, date, total and status; a row opens the order. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderList rows={sample.orders_table} states={sample.order_states} />
      <OrderList rows={sample.orders_table} states={sample.order_states} variant="ledger" />
    </View>
  );
}
