import { View } from "nsh";
import { InstitutionalHoldings } from "ely/finance";
import { sample } from "../samples/finance";

/** 0429 InstitutionalHoldings: who owns the stock: the top holders' shares on a pie, each holder's position and quarter change in a table. */
export function Demo() {
  return (
    <View class="gap-6">
      <InstitutionalHoldings holders={sample.holders} shares={[8.4, 6.7, 3.9, 2.1, 1.8]} rows={sample.holder_rows} />
      <InstitutionalHoldings holders={sample.holders} shares={[8.4, 6.7, 3.9, 2.1, 1.8]} rows={sample.holder_rows} variant="donut" />
    </View>
  );
}
