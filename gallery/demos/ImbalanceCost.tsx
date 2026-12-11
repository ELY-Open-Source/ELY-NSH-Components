import { View } from "nsh";
import { ImbalanceCost } from "ely/energy";
import { sample } from "../samples/energy";

/** 2367 ImbalanceCost: imbalance charges: the cost this month and its change, the long and short volumes each day, and the imbalance prices. */
export function Demo() {
  return (
    <View class="gap-6">
      <ImbalanceCost cost="€38,120" delta="+14%" days={sample.weekdays} volumes={sample.imbalance} prices={sample.imbalance_prices} />
      <ImbalanceCost cost="€9,870" delta="-32%" days={sample.weekdays} volumes={sample.imbalance} prices={sample.imbalance_prices} variant="plate" />
    </View>
  );
}
