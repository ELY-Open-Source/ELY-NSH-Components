import { View } from "nsh";
import { PayoutDashboard } from "ely/media";
import { sample } from "../samples/media";

/** 2045 PayoutDashboard: what a creator is owed: the balance, how near it is to the payout floor, the past payouts in a ledger, and a withdraw key once the floor is met. */
export function Demo() {
  return (
    <View class="gap-6">
      <PayoutDashboard balance={142.5} floor={100} currency="EUR" payouts={sample.payouts} />
      <PayoutDashboard balance={64.2} floor={100} currency="EUR" payouts={sample.payouts} variant="striped" />
    </View>
  );
}
