import { View } from "nsh";
import { PayoutsPanel } from "ely/commerce";
import { sample } from "../samples/commerce";

/** 0700 PayoutsPanel: what the shop is owed: the balance and next payout, payouts by month as bars, past payouts as a table, and a key to pay out now. */
export function Demo() {
  return (
    <View class="gap-6">
      <PayoutsPanel balance={8421.37} next={sample.payout_date} months={sample.months} amounts={[18200, 21400, 19850, 24310]} rows={sample.payouts} currency="USD" />
      <PayoutsPanel balance={8421.37} next={sample.payout_date} months={sample.months} amounts={[18200, 21400, 19850, 24310]} rows={sample.payouts} currency="USD" variant="ledger" />
    </View>
  );
}
