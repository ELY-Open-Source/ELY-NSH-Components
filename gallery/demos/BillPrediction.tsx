import { View } from "nsh";
import { BillPrediction } from "ely/energy";
import { sample } from "../samples/energy";

/** 2377 BillPrediction: the next bill: the bill expected and its change, how far through the billing period, and the cost so far against the projection. */
export function Demo() {
  return (
    <View class="gap-6">
      <BillPrediction predicted="$148" delta="+9%" elapsed={60} days={sample.bill_days} cost={sample.bill_cost} />
      <BillPrediction predicted="$96" delta="-12%" elapsed={30} days={sample.bill_days} cost={sample.bill_cost} variant="ink" />
    </View>
  );
}
