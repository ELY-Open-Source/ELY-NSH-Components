import { View } from "nsh";
import { RateComparisonTable } from "ely/banking";
import { sample } from "../samples/banking";

/** 0566 RateComparisonTable: lenders' rates side by side: each one's APR as a bar, then their rate, fees and terms in columns, the lowest APR marked. */
export function Demo() {
  return (
    <View class="gap-6">
      <RateComparisonTable lenders={sample.lenders} aprs={[6.49, 5.92, 7.15]} features={sample.lender_features} />
      <RateComparisonTable lenders={sample.lenders} aprs={[6.49, 5.92, 7.15]} features={sample.lender_features} variant="columns" />
    </View>
  );
}
