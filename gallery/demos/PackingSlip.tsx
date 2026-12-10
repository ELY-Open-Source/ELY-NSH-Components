import { View } from "nsh";
import { PackingSlip } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0692 PackingSlip: the slip that goes in the box: the shop's stamp, the order's facts, the lines to pack as a table, the order number as bars, and a print key. */
export function Demo() {
  return (
    <View class="gap-6">
      <PackingSlip store={sample.brand} order={sample.order_number} details={sample.slip_details} rows={sample.slip_rows} />
      <PackingSlip store={sample.brand} order={sample.order_number} details={sample.slip_details} rows={sample.slip_rows} variant="plate" />
    </View>
  );
}
