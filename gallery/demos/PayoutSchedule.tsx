import { View } from "nsh";
import { PayoutSchedule } from "ely/banking";
import { sample } from "../samples/banking";

/** 0540 PayoutSchedule: when a merchant is paid out: daily, weekly or monthly, a countdown to the next payout and the coming ones on a rail. */
export function Demo() {
  return (
    <View class="gap-6">
      <PayoutSchedule value={1} next={Date.now() + 172800000} dates={sample.payout_dates} amounts={sample.payout_amounts} />
      <PayoutSchedule value={0} next={Date.now() + 36000000} dates={sample.payout_dates} amounts={sample.payout_amounts} variant="ledger" />
    </View>
  );
}
