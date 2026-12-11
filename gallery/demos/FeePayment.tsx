import { View } from "nsh";
import { FeePayment } from "ely/gov";
import { sample } from "../samples/gov";

/** 2423 FeePayment: paying a fee: the items and amounts in a ledger, the total, how to pay, and the card form or the payment note with a pay key. */
export function Demo() {
  return (
    <View class="gap-6">
      <FeePayment reference="FEE-88213" items={sample.fee_items} total={186.5} />
      <FeePayment reference="FEE-88213" items={sample.fee_items} total={186.5} variant="fields" />
    </View>
  );
}
