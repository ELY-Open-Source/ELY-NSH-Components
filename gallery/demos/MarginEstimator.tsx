import { View } from "nsh";
import { MarginEstimator } from "ely/finance";

/** 0393 MarginEstimator: the margin an order would take: quantity, price and leverage in, the account's margin use on a gauge and the requirements listed. */
export function Demo() {
  return (
    <View class="gap-6">
      <MarginEstimator price={189.34} equity={120000} used={36000} />
      <MarginEstimator price={189.34} equity={40000} used={31000} variant="meter" size="small" />
    </View>
  );
}
