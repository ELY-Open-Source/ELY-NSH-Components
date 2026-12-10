import { View } from "nsh";
import { OrderDetail } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0648 OrderDetail: everything about one order: its facts as pairs, its lines as a table, and what has happened to it as a timeline; a help key at the foot. */
export function Demo() {
  return (
    <View class="gap-6">
      <OrderDetail details={sample.order_details} rows={sample.order_rows} events={sample.order_events} times={sample.order_times} />
      <OrderDetail details={sample.order_details} rows={sample.order_rows} events={sample.order_events} times={sample.order_times} variant="ledger" />
    </View>
  );
}
