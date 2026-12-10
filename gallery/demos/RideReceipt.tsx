import { View } from "nsh";
import { RideReceipt } from "ely/travel";
import { sample } from "../samples/travel";

/** 1743 RideReceipt: the ride's receipt: the route from and to, each line of the charge in a table, the total, and a key to download it. */
export function Demo() {
  return (
    <View class="gap-6">
      <RideReceipt route={sample.receipt_route} rows={sample.receipt_rows} total={sample.receipt_total} />
      <RideReceipt route={sample.receipt_route} rows={sample.receipt_rows} total={sample.receipt_total} variant="striped" />
    </View>
  );
}
