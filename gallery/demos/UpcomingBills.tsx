import { View } from "nsh";
import { UpcomingBills } from "ely/banking";
import { sample } from "../samples/banking";

/** 0482 UpcomingBills: bills on a rail in due order, the picked one opened with its amount and paid with one key. */
export function Demo() {
  return (
    <View class="gap-6">
      <UpcomingBills names={sample.bill_names} dues={sample.bill_dues} amounts={sample.bill_amounts} />
      <UpcomingBills names={sample.bill_names} dues={sample.bill_dues} amounts={sample.bill_amounts} variant="ledger" />
    </View>
  );
}
