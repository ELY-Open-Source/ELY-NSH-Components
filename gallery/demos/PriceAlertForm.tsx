import { View } from "nsh";
import { PriceAlertForm } from "ely/finance";
import { sample } from "../samples/finance";

/** 0460 PriceAlertForm: an alert on a price: the level, crossing above or below, where to be told and whether it repeats. */
export function Demo() {
  return (
    <View class="gap-6">
      <PriceAlertForm symbol={sample.symbol} price={189.34} />
      <PriceAlertForm symbol={sample.symbol} price={189.34} variant="bare" size="small" />
    </View>
  );
}
