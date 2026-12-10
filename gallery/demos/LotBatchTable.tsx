import { View } from "nsh";
import { LotBatchTable } from "ely/logistics";
import { sample } from "../samples/logistics";

/** 0743 LotBatchTable: stock by lot: each SKU's lots folded under it with quantity, made and expiry dates; lots on hold counted on a badge. */
export function Demo() {
  return (
    <View class="gap-6">
      <LotBatchTable rows={sample.lot_rows} depths={[0, 1, 1, 0, 1]} held={1} />
      <LotBatchTable rows={sample.lot_rows} depths={[0, 1, 1, 0, 1]} held={0} variant="outline" />
    </View>
  );
}
