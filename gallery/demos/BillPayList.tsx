import { View } from "nsh";
import { BillPayList } from "ely/banking";
import { sample } from "../samples/banking";

/** 0537 BillPayList: bills ticked off as cards with due dates and amounts, the ticked total read out, all paid with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <BillPayList bills={sample.bill_names} dues={sample.bill_dues} amounts={[124.6, 58.2, 89.99, 42]} currency="USD" />
      <BillPayList bills={sample.bill_names} dues={sample.bill_dues} amounts={[124.6, 58.2, 89.99, 42]} currency="USD" variant="list" />
    </View>
  );
}
