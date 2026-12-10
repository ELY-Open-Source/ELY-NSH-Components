import { View } from "nsh";
import { BillingStatement } from "ely/medical";
import { sample } from "../samples/medical";

/** 0826 BillingStatement: a medical bill: each service with what was charged, what insurance paid and what the patient owes, the balance due large, and a key to pay it. */
export function Demo() {
  return (
    <View class="gap-6">
      <BillingStatement rows={sample.bill_rows} due={640} currency="NOK" />
      <BillingStatement rows={sample.bill_rows} due={0} currency="NOK" variant="striped" />
    </View>
  );
}
