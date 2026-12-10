import { View } from "nsh";
import { OptionStrategyBuilder } from "ely/finance";

/** 0384 OptionStrategyBuilder: option legs from a strategy preset, the payoff at expiry drawn across prices and the maximum profit, loss and breakeven read off it. */
export function Demo() {
  return (
    <View class="gap-6">
      <OptionStrategyBuilder price={189.34} legs={[[1, 185, 1, 7.1], [1, 195, -1, 2.4]]} />
      <OptionStrategyBuilder price={189.34} legs={[[1, 190, 1, 4.2], [-1, 190, 1, 4.6]]} value={2} variant="area" />
    </View>
  );
}
