import { View } from "nsh";
import { PaymentHistoryEnergy } from "ely/energy";
import { sample } from "../samples/energy";

/** 2389 PaymentHistoryEnergy: bill payments: the balance due, a key to pay it, and each payment with date, amount, method and status, to open. */
export function Demo() {
  return (
    <View class="gap-6">
      <PaymentHistoryEnergy balance={84.12} payments={sample.energy_payments} />
      <PaymentHistoryEnergy balance={0} payments={sample.energy_payments} variant="outline" />
    </View>
  );
}
