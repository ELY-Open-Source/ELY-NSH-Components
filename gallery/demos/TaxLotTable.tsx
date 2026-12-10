import { View } from "nsh";
import { TaxLotTable } from "ely/finance";
import { sample } from "../samples/finance";

/** 0411 TaxLotTable: a holding's tax lots with acquired date, cost and gain, short or long term on a tag; lots to sell are ticked and summed. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaxLotTable lots={sample.lots} gains={[693, 241.5, -88.2, 412]} />
      <TaxLotTable lots={sample.lots} gains={[693, 241.5, -88.2, 412]} variant="outline" size="small" />
    </View>
  );
}
