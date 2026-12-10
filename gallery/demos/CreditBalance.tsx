import { View } from "nsh";
import { CreditBalance } from "ely/saas";
import { sample } from "../samples/saas";

/** 1113 CreditBalance: prepaid credit: the balance, its burn day by day as a trace, how many days it lasts at that rate, and an amount to top up with a buy key. */
export function Demo() {
  return (
    <View class="gap-6">
      <CreditBalance balance={482.5} currency="USD" burn={sample.burn} />
      <CreditBalance balance={36} currency="USD" burn={sample.burn} variant="delta" />
    </View>
  );
}
